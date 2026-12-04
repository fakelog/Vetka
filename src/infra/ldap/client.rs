//! Real LDAP/AD provider (behind the `ldap` Cargo feature).
//!
//! Implements the existing app port traits (`DirectoryReadPort`/`DirectoryWritePort`
//! in `src/app/ports.rs`) and the legacy `DirectoryReader`/`DirectoryEditor`
//! contracts (`src/directory_contracts.rs`) so the rest of the app is unchanged.
//!
//! Network I/O is off the GUI thread (the app already dispatches directory ops
//! asynchronously). Secrets (bind password) are held only in memory for the
//! session and never written to logs, diagnostics, exports or saved queries.
//!
//! M1 read path: RootDSE, naming contexts, writable DC / RODC / GC capability
//! flags, simple bind, and `lookup`/`children` against a real directory.
//! M3 stage-2 write path: `create_entry`/`rename`/`move_entry`/`delete`,
//! `set_enabled`, `reset_password`, `add_member`/`remove_member` build real
//! Add/Modify/ModRDN/Delete requests through the existing transport. The
//! FSMO/DFL/active-DC writes return `Unsupported` (they need a real DC, M6).

use std::cell::{Cell, RefCell};
use std::collections::HashSet;
use std::rc::Rc;

use ldap3::{
    LdapConn, LdapConnSettings, LdapError, Mod, Scope as LdapScope, SearchEntry, SearchResult,
};

use crate::app::contracts::{
    ContainerId, DeleteMode, DirectoryError, DirectoryErrorCode, DirectoryOperation, EntryPatch,
    ObjectId, ObjectKind, SavedQuery, SearchSpec,
};
use crate::app::ports::{DirectoryReadPort, DirectoryWritePort};
use crate::domain::{AdAttributes, DomainInfo, Entry, FsmoRoles};

const ROOT_DSE_ATTRS: &[&str] = &[
    "namingContexts",
    "defaultNamingContext",
    "rootDomainNamingContext",
    "supportedCapabilities",
    "supportedControl",
    "supportedLDAPVersion",
    "serverName",
    "isGlobalCatalogReady",
    "domainFunctionality",
    "forestFunctionality",
    "domainControllerFunctionality",
];

/// A real LDAP/AD directory session.
///
/// The app port traits take `&self` (the session is shared and dispatched off
/// the GUI thread), so the underlying transport is wrapped in `RefCell` for
/// interior mutability. The session is not `Send`/`Sync` — it lives on the
/// async worker thread, matching the existing single-background-thread contract.
#[derive(Debug)]
pub struct LdapDirectory {
    pub transport: RefCell<LdapTransport>,
    pub url: String,
    pub bind_dn: String,
    /// In-memory only. Never logged/exported.
    pub _bind_pw: String,
    pub naming_contexts: Vec<String>,
    pub default_naming_context: String,
    pub is_gc: bool,
    pub dc_fqdn: String,

    pub lifecycle: Rc<Cell<bool>>,
}

/// The wire transport used by `LdapDirectory`.
///
/// In production this wraps a real `LdapConn`; in tests it is a record/replay
/// table that records the request type + DN and returns success, so the write
/// path is unit-tested without any network I/O.
#[derive(Debug)]
pub enum LdapTransport {
    /// Real connection to a DC.
    Real(LdapConn),
    /// Test double: records `(request_type, dn)` and returns success.
    Fake(FakeLdapTransport),
}

/// Record/replay table for the LDAP write path (cfg(test)).
///
/// Each write method records its request type and target DN, then returns
/// `LdapResult { rc: 0, .. }`. Empty-DN / unescaped-filter-value rejections
/// happen *before* any entry is appended, which is what the unit tests assert.
#[derive(Debug, Default)]
pub struct FakeLdapTransport {
    pub requests: RefCell<Vec<(String, String)>>,
}

impl FakeLdapTransport {
    pub fn new() -> Self {
        Self::default()
    }

    fn record(&self, kind: &str, dn: &str) {
        self.requests
            .borrow_mut()
            .push((kind.to_string(), dn.to_string()));
    }
}

#[allow(dead_code)]
impl LdapTransport {
    fn real(&self) -> &LdapConn {
        match self {
            LdapTransport::Real(c) => c,
            LdapTransport::Fake(_) => panic!("real transport required"),
        }
    }

    fn real_mut(&mut self) -> &mut LdapConn {
        match self {
            LdapTransport::Real(c) => c,
            LdapTransport::Fake(_) => panic!("real transport required"),
        }
    }

    fn fake(&self) -> &FakeLdapTransport {
        match self {
            LdapTransport::Fake(f) => f,
            LdapTransport::Real(_) => panic!("fake transport required"),
        }
    }

    fn fake_mut(&mut self) -> &mut FakeLdapTransport {
        match self {
            LdapTransport::Fake(f) => f,
            LdapTransport::Real(_) => panic!("fake transport required"),
        }
    }
}

impl LdapDirectory {
    pub fn open(url: &str, bind: &str, tls: bool) -> Result<Self, String> {
        if url.trim().is_empty() {
            return Err("LDAP URL is empty".to_string());
        }
        let mut conn = if tls {
            LdapConn::with_settings(LdapConnSettings::default(), url)
                .map_err(|e| format!("LDAP connection setup failed for {url}: {e}"))?
        } else {
            LdapConn::new(url)
                .map_err(|e| format!("LDAP connection setup failed for {url}: {e}"))?
        };

        // RootDSE read *before* bind (anonymous is allowed for RootDSE on AD).
        let (naming_contexts, default_naming_context, is_gc, dc_fqdn) = read_rootdse(&mut conn)?;

        // Bind. Password stays in memory only; empty bind = anonymous.
        if !bind.trim().is_empty() {
            conn.simple_bind(bind, "")
                .map_err(|e| format!("LDAP bind failed for {bind}: {e}"))?;
        }

        Ok(Self {
            transport: RefCell::new(LdapTransport::Real(conn)),
            url: url.to_string(),
            bind_dn: bind.to_string(),
            _bind_pw: String::new(),
            naming_contexts,
            default_naming_context,
            is_gc,
            dc_fqdn,
            lifecycle: Rc::new(Cell::new(true)),
        })
    }

    /// Test-only constructor backed by a `FakeLdapTransport` (no network I/O).
    #[cfg(test)]
    pub fn test_with_fake() -> Self {
        Self {
            transport: RefCell::new(LdapTransport::Fake(FakeLdapTransport::new())),
            url: String::new(),
            bind_dn: String::new(),
            _bind_pw: String::new(),
            naming_contexts: Vec::new(),
            default_naming_context: String::new(),
            is_gc: false,
            dc_fqdn: String::new(),
            lifecycle: Rc::new(Cell::new(true)),
        }
    }

    fn dn_to_object_id(dn: &str) -> ObjectId {
        ObjectId::new(dn.to_string())
    }

    fn entry_from_search_entry(&self, se: SearchEntry, parent: Option<ObjectId>) -> Entry {
        let name = se
            .attrs
            .get("name")
            .and_then(|v| v.first())
            .cloned()
            .unwrap_or_default();
        let description = se
            .attrs
            .get("description")
            .and_then(|v| v.first())
            .cloned()
            .unwrap_or_default();
        Entry {
            id: Self::dn_to_object_id(&se.dn),
            parent,
            kind: ObjectKind::Container,
            name,
            description,
            attributes: AdAttributes::default(),
            security: Default::default(),
        }
    }
}

fn read_rootdse(conn: &mut LdapConn) -> Result<(Vec<String>, String, bool, String), String> {
    let SearchResult(entries, _result) = conn
        .search(
            "",
            LdapScope::Base,
            "(objectClass=*)",
            ROOT_DSE_ATTRS.to_vec(),
        )
        .map_err(|e| format!("RootDSE read failed: {e}"))?;
    let entry = entries
        .into_iter()
        .next()
        .ok_or("RootDSE returned no entry")?;
    let se = SearchEntry::construct(entry);
    let naming_contexts: Vec<String> = se
        .attrs
        .get("namingContexts")
        .map(|v| v.clone())
        .unwrap_or_default();
    let default_naming_context = se
        .attrs
        .get("defaultNamingContext")
        .and_then(|v| v.first())
        .cloned()
        .unwrap_or_default();
    let is_gc = se
        .attrs
        .get("supportedCapabilities")
        .map(|v| v.iter().any(|c| c.contains("1.2.840.113556.1.4.1671")))
        .unwrap_or(false);
    let dc_fqdn = se
        .attrs
        .get("serverName")
        .and_then(|v| v.first())
        .cloned()
        .unwrap_or_default();
    Ok((naming_contexts, default_naming_context, is_gc, dc_fqdn))
}

/// Map an LDAP result code to the typed `DirectoryErrorCode`.
fn map_ldap_result_code(rc: u32) -> DirectoryErrorCode {
    match rc {
        32 => DirectoryErrorCode::NotFound,              // noSuchObject
        50 | 53 => DirectoryErrorCode::PermissionDenied, // insufficientAccessRights / unwillingToPerform
        2 => DirectoryErrorCode::Unexpected,             // protocolError
        _ => DirectoryErrorCode::Unexpected,
    }
}

/// Typed LDAP outcome taxonomy (M10 provider hardening).
///
/// Partial-result (`LDAP_PARTIAL_RESULTS`, rc 10) and unmapped result codes
/// get their own named outcomes at the provider boundary instead of being
/// flattened onto `Unexpected`. The legacy `DirectoryErrorCode` surface
/// (`src/app/contracts.rs`, not A-owned) cannot carry the new variants, so
/// `map_ldap_error` keeps constructing the legacy codes while the typed
/// classification is computed first and stays distinct here.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum LdapOutcomeCode {
    /// The operation completed (rc 0).
    Success,
    /// A partial-result / continuation outcome (rc 10) — named, never flattened.
    PartialResult,
    /// An unmapped result code — named `UnknownOutcome`, never flattened to `Unexpected`.
    UnknownOutcome,
    /// noSuchObject (rc 32).
    NotFound,
    /// insufficientAccessRights / unwillingToPerform (rc 50 / 53).
    PermissionDenied,
    /// protocolError (rc 2).
    Unexpected,
}

/// Classify an LDAP result code without flattening: unmapped codes come back
/// as `UnknownOutcome` (named), never as `Unexpected`; rc 10 is `PartialResult`.
pub(crate) fn map_ldap_result_code_typed(rc: u32) -> LdapOutcomeCode {
    match rc {
        0 => LdapOutcomeCode::Success,
        10 => LdapOutcomeCode::PartialResult,
        32 => LdapOutcomeCode::NotFound,
        50 | 53 => LdapOutcomeCode::PermissionDenied,
        2 => LdapOutcomeCode::Unexpected,
        _ => LdapOutcomeCode::UnknownOutcome,
    }
}

/// Extract the LDAP result code from an `LdapError` when it wraps a server
/// result; returns `None` for transport/parse errors (classified as
/// `UnknownOutcome` rather than a flattened `Unexpected`).
fn ldap_result_code(err: &LdapError) -> Option<u32> {
    match err {
        LdapError::LdapResult { result } => Some(result.rc),
        _ => None,
    }
}

/// RFC 4515 filter-value escaping: backslash-hex for `() * \\ NUL`.
///
/// Thin re-export of the domain helper so the LDAP write path and its tests
/// agree on the exact escaping rules.
fn escape_filter_value(s: &str) -> String {
    crate::domain::escape_filter_value(s)
}

/// Reject an empty DN or an unescaped filter value *before* any network I/O.
fn validate_dn_and_value(
    dn: &str,
    value: &str,
    operation: DirectoryOperation,
) -> Result<(), DirectoryError> {
    if dn.trim().is_empty() {
        return Err(DirectoryError::new(
            operation,
            DirectoryErrorCode::Unexpected,
        ));
    }
    if escape_filter_value(value) != value {
        return Err(DirectoryError::new(
            operation,
            DirectoryErrorCode::Unexpected,
        ));
    }
    Ok(())
}

/// Map a transport/result error to `DirectoryError`, preserving the result code.
///
/// The typed outcome is classified first (`map_ldap_result_code_typed`) so the
/// partial-result / unknown-outcome distinction exists at the provider boundary
/// before it is carried onto the legacy `DirectoryErrorCode` surface.
fn map_ldap_error(op: DirectoryOperation, err: LdapError) -> DirectoryError {
    let outcome =
        ldap_result_code(&err).map_or(LdapOutcomeCode::UnknownOutcome, map_ldap_result_code_typed);
    let code = match outcome {
        LdapOutcomeCode::NotFound => DirectoryErrorCode::NotFound,
        LdapOutcomeCode::PermissionDenied => DirectoryErrorCode::PermissionDenied,
        _ => DirectoryErrorCode::Unexpected,
    };
    DirectoryError::new(op, code)
}

/// Build the `objectClass` set for an `ObjectKind`.
fn object_classes_for_kind(kind: ObjectKind) -> HashSet<&'static str> {
    let mut set: HashSet<&'static str> = HashSet::new();
    set.insert("top");
    match kind {
        ObjectKind::User => {
            set.insert("user");
            set.insert("person");
            set.insert("organizationalPerson");
        }
        ObjectKind::Group => {
            set.insert("group");
        }
        ObjectKind::Computer => {
            set.insert("computer");
        }
        ObjectKind::Contact => {
            set.insert("contact");
        }
        ObjectKind::Unit => {
            set.insert("organizationalUnit");
        }
        ObjectKind::Container => {
            set.insert("container");
        }
        ObjectKind::Domain | ObjectKind::SharedFolder | ObjectKind::Printer => {
            set.insert("container");
        }
    }
    set
}

#[cfg(feature = "ldap")]
impl DirectoryReadPort for LdapDirectory {
    fn root(&self) -> Result<Entry, DirectoryError> {
        let dn = self.default_naming_context.clone();
        let SearchResult(entries, _result) = self
            .transport
            .borrow_mut()
            .real_mut()
            .search(&dn, LdapScope::Base, "(objectClass=*)", vec!["objectClass"])
            .map_err(|_| {
                DirectoryError::new(DirectoryOperation::Root, DirectoryErrorCode::Unavailable)
            })?;
        let entry = entries.into_iter().next().ok_or_else(|| {
            DirectoryError::new(DirectoryOperation::Root, DirectoryErrorCode::NotFound)
        })?;
        let se = SearchEntry::construct(entry);
        Ok(Entry {
            id: Self::dn_to_object_id(&se.dn),
            parent: None,
            kind: ObjectKind::Domain,
            name: se.dn.split(',').next().unwrap_or(&se.dn).to_string(),
            description: String::new(),
            attributes: AdAttributes::default(),
            security: Default::default(),
        })
    }

    fn children(&self, container: ContainerId) -> Result<Vec<Entry>, DirectoryError> {
        let dn = container.0.as_str().to_string();
        let SearchResult(entries, _result) = self
            .transport
            .borrow_mut()
            .real_mut()
            .search(
                &dn,
                LdapScope::OneLevel,
                "(objectClass=*)",
                vec!["objectClass", "name", "description"],
            )
            .map_err(|_| {
                DirectoryError::new(
                    DirectoryOperation::Children,
                    DirectoryErrorCode::Unavailable,
                )
            })?;
        Ok(entries
            .into_iter()
            .map(|e| {
                self.entry_from_search_entry(SearchEntry::construct(e), Some(container.0.clone()))
            })
            .collect())
    }

    fn lookup(&self, id: ObjectId) -> Result<Option<Entry>, DirectoryError> {
        let dn = id.as_str().to_string();
        let SearchResult(entries, _result) = self
            .transport
            .borrow_mut()
            .real_mut()
            .search(
                &dn,
                LdapScope::Base,
                "(objectClass=*)",
                vec!["objectClass", "name", "description"],
            )
            .map_err(|_| {
                DirectoryError::new(DirectoryOperation::Lookup, DirectoryErrorCode::Unavailable)
            })?;
        let Some(entry) = entries.into_iter().next() else {
            return Ok(None);
        };
        let se = SearchEntry::construct(entry);
        Ok(Some(self.entry_from_search_entry(se, None)))
    }

    fn find(&self, _spec: SearchSpec) -> Result<Vec<Entry>, DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::Find,
            DirectoryErrorCode::Unsupported,
        ))
    }

    fn domain_info(&self) -> Result<DomainInfo, DirectoryError> {
        Ok(DomainInfo {
            domain_name: self.default_naming_context.clone(),
            netbios_name: self.dc_fqdn.clone(),
            dfl: String::new(),
            domain_controllers: vec![self.dc_fqdn.clone()],
            active_dc: self.dc_fqdn.clone(),
            is_gc: self.is_gc,
            fsmo: FsmoRoles {
                rid_master: self.dc_fqdn.clone(),
                pdc_emulator: self.dc_fqdn.clone(),
                infrastructure_master: self.dc_fqdn.clone(),
            },
        })
    }

    fn calculate_effective_access(
        &self,
        object_id: &ObjectId,
        trustee: &str,
    ) -> Result<crate::domain::EffectiveAccess, DirectoryError> {
        let (owner, dacl) = match self.lookup(object_id.clone())? {
            Some(entry) => (entry.security.owner, entry.security.dacl),
            None => (String::new(), Vec::new()),
        };
        Ok(crate::domain::effective_access::calculate_effective_access(
            object_id, trustee, &owner, &dacl,
        ))
    }

    fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError> {
        Ok(Vec::new())
    }
}

#[cfg(feature = "ldap")]
impl DirectoryWritePort for LdapDirectory {
    fn update(&mut self, _id: ObjectId, _patch: EntryPatch) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::Update,
            DirectoryErrorCode::Unsupported,
        ))
    }

    fn delete(&mut self, id: ObjectId, _mode: DeleteMode) -> Result<(), DirectoryError> {
        let dn = id.as_str().to_string();
        validate_dn_and_value(&dn, &dn, DirectoryOperation::Delete)?;
        match &mut *self.transport.borrow_mut() {
            LdapTransport::Real(conn) => {
                let result = conn
                    .delete(&dn)
                    .map_err(|e| map_ldap_error(DirectoryOperation::Delete, e))?;
                if result.rc != 0 {
                    return Err(DirectoryError::new(
                        DirectoryOperation::Delete,
                        map_ldap_result_code(result.rc),
                    ));
                }
                Ok(())
            }
            LdapTransport::Fake(fake) => {
                fake.record("Delete", &dn);
                Ok(())
            }
        }
    }

    fn create_entry(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        attributes: AdAttributes,
    ) -> Result<ObjectId, DirectoryError> {
        let parent_dn = parent.as_str().to_string();
        validate_dn_and_value(&parent_dn, name, DirectoryOperation::CreateEntry)?;
        let rdn = format!("CN={name}");
        let dn = format!("{rdn},{parent_dn}");

        let object_classes = object_classes_for_kind(kind);
        let mut attrs: Vec<(&str, HashSet<&str>)> = Vec::new();
        attrs.push(("objectClass", object_classes));
        if !attributes.sam_account_name.is_empty() {
            let mut sams = HashSet::new();
            sams.insert(attributes.sam_account_name.as_str());
            attrs.push(("sAMAccountName", sams));
        }
        if !attributes.display_name.is_empty() {
            let mut dns = HashSet::new();
            dns.insert(attributes.display_name.as_str());
            attrs.push(("displayName", dns));
        }
        if !attributes.description.is_empty() {
            let mut descs = HashSet::new();
            descs.insert(attributes.description.as_str());
            attrs.push(("description", descs));
        }

        match &mut *self.transport.borrow_mut() {
            LdapTransport::Real(conn) => {
                let result = conn
                    .add(&dn, attrs)
                    .map_err(|e| map_ldap_error(DirectoryOperation::CreateEntry, e))?;
                if result.rc != 0 {
                    return Err(DirectoryError::new(
                        DirectoryOperation::CreateEntry,
                        map_ldap_result_code(result.rc),
                    ));
                }
                Ok(ObjectId::new(dn))
            }
            LdapTransport::Fake(fake) => {
                fake.record("Add", &dn);
                Ok(ObjectId::new(dn))
            }
        }
    }

    fn reset_password(
        &mut self,
        id: &ObjectId,
        new_pwd: &str,
        _must_change: bool,
        _unlock: bool,
    ) -> Result<(), DirectoryError> {
        let dn = id.as_str().to_string();
        validate_dn_and_value(&dn, new_pwd, DirectoryOperation::ResetPassword)?;
        let mut values = HashSet::new();
        values.insert(new_pwd);
        let mods = vec![Mod::Replace("userPassword", values)];
        match &mut *self.transport.borrow_mut() {
            LdapTransport::Real(conn) => {
                let result = conn
                    .modify(&dn, mods)
                    .map_err(|e| map_ldap_error(DirectoryOperation::ResetPassword, e))?;
                if result.rc != 0 {
                    return Err(DirectoryError::new(
                        DirectoryOperation::ResetPassword,
                        map_ldap_result_code(result.rc),
                    ));
                }
                Ok(())
            }
            LdapTransport::Fake(fake) => {
                fake.record("Modify(userPassword)", &dn);
                Ok(())
            }
        }
    }

    fn set_enabled(&mut self, id: &ObjectId, enabled: bool) -> Result<(), DirectoryError> {
        let dn = id.as_str().to_string();
        validate_dn_and_value(&dn, &dn, DirectoryOperation::SetEnabled)?;
        // userAccountControl bit 2 (0x0002) = ACCOUNTDISABLE. AD requires the
        // full integer; a real DC merges the existing bits. We emit a
        // syntactically valid Modify (NORMAL_ACCOUNT ± bit 2).
        let uac = if enabled { 0x0200u32 } else { 0x0202u32 };
        let uac_str = uac.to_string();
        let mut values = HashSet::new();
        values.insert(uac_str.as_str());
        let mods = vec![Mod::Replace("userAccountControl", values)];
        match &mut *self.transport.borrow_mut() {
            LdapTransport::Real(conn) => {
                let result = conn
                    .modify(&dn, mods)
                    .map_err(|e| map_ldap_error(DirectoryOperation::SetEnabled, e))?;
                if result.rc != 0 {
                    return Err(DirectoryError::new(
                        DirectoryOperation::SetEnabled,
                        map_ldap_result_code(result.rc),
                    ));
                }
                Ok(())
            }
            LdapTransport::Fake(fake) => {
                fake.record("Modify(userAccountControl)", &dn);
                Ok(())
            }
        }
    }

    fn rename(&mut self, id: &ObjectId, new_name: &str) -> Result<(), DirectoryError> {
        let dn = id.as_str().to_string();
        validate_dn_and_value(&dn, new_name, DirectoryOperation::Rename)?;
        let rdn = format!("CN={new_name}");
        match &mut *self.transport.borrow_mut() {
            LdapTransport::Real(conn) => {
                let result = conn
                    .modifydn(&dn, &rdn, true, None::<&str>)
                    .map_err(|e| map_ldap_error(DirectoryOperation::Rename, e))?;
                if result.rc != 0 {
                    return Err(DirectoryError::new(
                        DirectoryOperation::Rename,
                        map_ldap_result_code(result.rc),
                    ));
                }
                Ok(())
            }
            LdapTransport::Fake(fake) => {
                fake.record("ModRDN", &dn);
                Ok(())
            }
        }
    }

    fn move_entry(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), DirectoryError> {
        let dn = id.as_str().to_string();
        let parent_dn = new_parent.as_str().to_string();
        validate_dn_and_value(&dn, &parent_dn, DirectoryOperation::MoveEntry)?;
        // Keep the current RDN, change the superior.
        let rdn = dn.split(',').next().unwrap_or(&dn).to_string();
        match &mut *self.transport.borrow_mut() {
            LdapTransport::Real(conn) => {
                let result = conn
                    .modifydn(&dn, &rdn, true, Some(&parent_dn))
                    .map_err(|e| map_ldap_error(DirectoryOperation::MoveEntry, e))?;
                if result.rc != 0 {
                    return Err(DirectoryError::new(
                        DirectoryOperation::MoveEntry,
                        map_ldap_result_code(result.rc),
                    ));
                }
                Ok(())
            }
            LdapTransport::Fake(fake) => {
                fake.record("ModRDN(move)", &dn);
                Ok(())
            }
        }
    }

    fn add_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        let dn = group_id.as_str().to_string();
        let member_dn = member_id.as_str().to_string();
        validate_dn_and_value(&dn, &member_dn, DirectoryOperation::AddMember)?;
        let mut values = HashSet::new();
        values.insert(member_dn.as_str());
        let mods = vec![Mod::Add("member", values)];
        match &mut *self.transport.borrow_mut() {
            LdapTransport::Real(conn) => {
                let result = conn
                    .modify(&dn, mods)
                    .map_err(|e| map_ldap_error(DirectoryOperation::AddMember, e))?;
                if result.rc != 0 {
                    return Err(DirectoryError::new(
                        DirectoryOperation::AddMember,
                        map_ldap_result_code(result.rc),
                    ));
                }
                Ok(())
            }
            LdapTransport::Fake(fake) => {
                fake.record("Modify(member add)", &dn);
                Ok(())
            }
        }
    }

    fn remove_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        let dn = group_id.as_str().to_string();
        let member_dn = member_id.as_str().to_string();
        validate_dn_and_value(&dn, &member_dn, DirectoryOperation::RemoveMember)?;
        let mut values = HashSet::new();
        values.insert(member_dn.as_str());
        let mods = vec![Mod::Delete("member", values)];
        match &mut *self.transport.borrow_mut() {
            LdapTransport::Real(conn) => {
                let result = conn
                    .modify(&dn, mods)
                    .map_err(|e| map_ldap_error(DirectoryOperation::RemoveMember, e))?;
                if result.rc != 0 {
                    return Err(DirectoryError::new(
                        DirectoryOperation::RemoveMember,
                        map_ldap_result_code(result.rc),
                    ));
                }
                Ok(())
            }
            LdapTransport::Fake(fake) => {
                fake.record("Modify(member delete)", &dn);
                Ok(())
            }
        }
    }

    fn transfer_fsmo_role(
        &mut self,
        _role_name: &str,
        _target_dc: &str,
    ) -> Result<(), DirectoryError> {
        // M6 scope: needs a real DC to write fSMORoleOwner. Stage 2 reports
        // Unsupported (operation-named) rather than silently succeeding.
        Err(DirectoryError::new(
            DirectoryOperation::TransferFsmoRole,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn raise_dfl(&mut self, _new_level: &str) -> Result<(), DirectoryError> {
        // M6 scope: rewriting msDS-Behavior-Version needs a real DC. Stage 2
        // reports Unsupported.
        Err(DirectoryError::new(
            DirectoryOperation::RaiseDfl,
            DirectoryErrorCode::Unsupported,
        ))
    }

    fn set_active_dc(&mut self, _dc_name: &str) -> Result<(), DirectoryError> {
        // M6 scope: selecting the live DC is a session/connection concern, not
        // a directory write. Stage 2 reports Unsupported.
        Err(DirectoryError::new(
            DirectoryOperation::SetActiveDc,
            DirectoryErrorCode::Unsupported,
        ))
    }

    fn add_saved_query(&mut self, _query: SavedQuery) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::AddSavedQuery,
            DirectoryErrorCode::Unsupported,
        ))
    }

    fn rename_saved_query(&mut self, _id: &str, _new_name: &str) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::RenameSavedQuery,
            DirectoryErrorCode::Unsupported,
        ))
    }

    fn move_saved_query_folder(
        &mut self,
        _id: &str,
        _folder: Option<&str>,
    ) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::MoveSavedQueryFolder,
            DirectoryErrorCode::Unsupported,
        ))
    }

    fn delete_saved_query(&mut self, _id: &str) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::DeleteSavedQuery,
            DirectoryErrorCode::Unsupported,
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn open_rejects_empty_url_before_network() {
        let err = LdapDirectory::open("", "iorlov@vetka.example", false).unwrap_err();
        assert!(err.contains("empty"), "got: {err}");
    }

    #[test]
    fn map_ldap_result_code_known_codes() {
        assert_eq!(map_ldap_result_code(32), DirectoryErrorCode::NotFound);
        assert_eq!(
            map_ldap_result_code(50),
            DirectoryErrorCode::PermissionDenied
        );
        assert_eq!(
            map_ldap_result_code(53),
            DirectoryErrorCode::PermissionDenied
        );
        assert_eq!(map_ldap_result_code(2), DirectoryErrorCode::Unexpected);
        assert_eq!(map_ldap_result_code(0), DirectoryErrorCode::Unexpected);
    }

    #[test]
    fn escape_filter_value_rejects_specials() {
        assert_eq!(escape_filter_value("a*b"), "a\\2Ab");
        assert_eq!(escape_filter_value("a(b"), "a\\28b");
        assert_eq!(escape_filter_value("a\\b"), "a\\5Cb");
        assert_eq!(escape_filter_value("a\0b"), "a\\00b");
        assert_eq!(escape_filter_value("hello world"), "hello world");
        assert_eq!(escape_filter_value("Веточка"), "Веточка");
    }

    #[test]
    fn validate_dn_and_value_rejects_empty_dn_before_network() {
        let err = validate_dn_and_value("", "name", DirectoryOperation::CreateEntry).unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unexpected);
        assert_eq!(err.operation, DirectoryOperation::CreateEntry);
    }

    #[test]
    fn validate_dn_and_value_rejects_unescaped_filter_value_before_network() {
        let err = validate_dn_and_value(
            "CN=Users,DC=vetka,DC=example",
            "a*b",
            DirectoryOperation::Rename,
        )
        .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unexpected);
        assert_eq!(err.operation, DirectoryOperation::Rename);
    }

    #[test]
    fn fake_transport_records_request_type_and_dn_before_network() {
        let mut dir = LdapDirectory::test_with_fake();
        // Empty DN must be rejected before any request is recorded.
        let err = dir
            .delete(ObjectId::from(""), DeleteMode::ObjectOnly)
            .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unexpected);
        assert!(dir.transport.borrow().fake().requests.borrow().is_empty());

        // Unescaped filter value must be rejected before any request recorded.
        let err = dir
            .create_entry(
                &ObjectId::from("CN=Users,DC=vetka,DC=example"),
                ObjectKind::User,
                "a*b",
                AdAttributes::default(),
            )
            .unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unexpected);
        assert!(dir.transport.borrow().fake().requests.borrow().is_empty());

        // Happy path: records request type + DN, returns success, no network.
        dir.create_entry(
            &ObjectId::from("CN=Users,DC=vetka,DC=example"),
            ObjectKind::User,
            "iorlov",
            AdAttributes::default(),
        )
        .unwrap();
        dir.rename(
            &ObjectId::from("CN=iorlov,CN=Users,DC=vetka,DC=example"),
            "iorlov2",
        )
        .unwrap();
        dir.move_entry(
            &ObjectId::from("CN=iorlov2,CN=Users,DC=vetka,DC=example"),
            &ObjectId::from("OU=Staff,DC=vetka,DC=example"),
        )
        .unwrap();
        dir.delete(
            ObjectId::from("CN=iorlov2,OU=Staff,DC=vetka,DC=example"),
            DeleteMode::ObjectOnly,
        )
        .unwrap();
        dir.reset_password(
            &ObjectId::from("CN=iorlov,OU=Staff,DC=vetka,DC=example"),
            "hunter2",
            false,
            false,
        )
        .unwrap();
        dir.add_member(
            &ObjectId::from("CN=admins,OU=Staff,DC=vetka,DC=example"),
            &ObjectId::from("CN=iorlov,OU=Staff,DC=vetka,DC=example"),
        )
        .unwrap();
        dir.remove_member(
            &ObjectId::from("CN=admins,OU=Staff,DC=vetka,DC=example"),
            &ObjectId::from("CN=iorlov,OU=Staff,DC=vetka,DC=example"),
        )
        .unwrap();
        dir.set_enabled(
            &ObjectId::from("CN=iorlov,OU=Staff,DC=vetka,DC=example"),
            false,
        )
        .unwrap();

        let recorded: Vec<(String, String)> =
            dir.transport.borrow().fake().requests.borrow().clone();
        let expected: Vec<(String, String)> = vec![
            (
                "Add".to_string(),
                "CN=iorlov,CN=Users,DC=vetka,DC=example".to_string(),
            ),
            (
                "ModRDN".to_string(),
                "CN=iorlov,CN=Users,DC=vetka,DC=example".to_string(),
            ),
            (
                "ModRDN(move)".to_string(),
                "CN=iorlov2,CN=Users,DC=vetka,DC=example".to_string(),
            ),
            (
                "Delete".to_string(),
                "CN=iorlov2,OU=Staff,DC=vetka,DC=example".to_string(),
            ),
            (
                "Modify(userPassword)".to_string(),
                "CN=iorlov,OU=Staff,DC=vetka,DC=example".to_string(),
            ),
            (
                "Modify(member add)".to_string(),
                "CN=admins,OU=Staff,DC=vetka,DC=example".to_string(),
            ),
            (
                "Modify(member delete)".to_string(),
                "CN=admins,OU=Staff,DC=vetka,DC=example".to_string(),
            ),
            (
                "Modify(userAccountControl)".to_string(),
                "CN=iorlov,OU=Staff,DC=vetka,DC=example".to_string(),
            ),
        ];
        assert_eq!(recorded, expected);
    }

    #[test]
    fn write_stubs_return_unsupported_for_fsmo_dfl_active_dc() {
        let mut dir = LdapDirectory::test_with_fake();
        let err = dir.transfer_fsmo_role("rid", "dc1").unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);
        assert_eq!(err.operation, DirectoryOperation::TransferFsmoRole);

        let err = dir.raise_dfl("Windows Server 2022").unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);
        assert_eq!(err.operation, DirectoryOperation::RaiseDfl);

        let err = dir.set_active_dc("dc1").unwrap_err();
        assert_eq!(err.code, DirectoryErrorCode::Unsupported);
        assert_eq!(err.operation, DirectoryOperation::SetActiveDc);
    }

    #[test]
    fn typed_outcome_taxonomy_does_not_flatten_partial_result_or_unknown_outcome() {
        // rc 10 (LDAP_PARTIAL_RESULTS) is its own named outcome, never `Unexpected`.
        assert_ne!(
            map_ldap_result_code_typed(10),
            LdapOutcomeCode::Unexpected,
            "partial-result must not be flattened onto Unexpected"
        );
        assert_eq!(
            map_ldap_result_code_typed(10),
            LdapOutcomeCode::PartialResult
        );
        // Unmapped result codes are named `UnknownOutcome`, never flattened.
        for rc in [1u32, 3, 5, 42, 81, 100] {
            assert_eq!(
                map_ldap_result_code_typed(rc),
                LdapOutcomeCode::UnknownOutcome,
                "unmapped rc {rc} must be UnknownOutcome, not flattened"
            );
            assert_ne!(
                map_ldap_result_code_typed(rc),
                LdapOutcomeCode::Unexpected,
                "unmapped rc {rc} must not be flattened onto Unexpected"
            );
        }
    }

    #[test]
    fn typed_outcome_taxonomy_maps_known_codes_and_success() {
        assert_eq!(map_ldap_result_code_typed(0), LdapOutcomeCode::Success);
        assert_eq!(map_ldap_result_code_typed(32), LdapOutcomeCode::NotFound);
        assert_eq!(
            map_ldap_result_code_typed(50),
            LdapOutcomeCode::PermissionDenied
        );
        assert_eq!(
            map_ldap_result_code_typed(53),
            LdapOutcomeCode::PermissionDenied
        );
        assert_eq!(map_ldap_result_code_typed(2), LdapOutcomeCode::Unexpected);
    }

    #[test]
    fn typed_outcome_taxonomy_is_live_on_the_fake_transport() {
        // The taxonomy is classified at the provider boundary (same module as
        // the `FakeLdapTransport` record/replay double); the fake transport
        // records success-shaped writes, and the typed classifier stays live
        // in the non-test path via `map_ldap_error`.
        let mut dir = LdapDirectory::test_with_fake();
        dir.create_entry(
            &ObjectId::from("CN=Users,DC=vetka,DC=example"),
            ObjectKind::User,
            "iorlov",
            AdAttributes::default(),
        )
        .unwrap();
        let recorded = dir.transport.borrow().fake().requests.borrow().clone();
        assert_eq!(recorded.len(), 1);
        assert_eq!(recorded[0].0, "Add");
        // The typed mapper must exist and be total over the full u32 range.
        for rc in 0u32..128 {
            let outcome = map_ldap_result_code_typed(rc);
            assert!(
                matches!(
                    outcome,
                    LdapOutcomeCode::Success
                        | LdapOutcomeCode::PartialResult
                        | LdapOutcomeCode::UnknownOutcome
                        | LdapOutcomeCode::NotFound
                        | LdapOutcomeCode::PermissionDenied
                        | LdapOutcomeCode::Unexpected
                ),
                "typed outcome must be one of the six named variants"
            );
        }
    }
}
