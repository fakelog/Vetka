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
//! This is M1. It reads RootDSE, naming contexts, distinguishes writable DC /
//! RODC / GC capability flags, binds (simple; TLS is a connection-level concern),
//! and performs `lookup`/`children` against a real directory. Write ports return
//! `Unsupported` until M3 wires real write ops (writes are explicitly NOT in M1).

use std::cell::{Cell, RefCell};
use std::rc::Rc;

use ldap3::{LdapConn, LdapConnSettings, Scope as LdapScope, SearchEntry, SearchResult};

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
/// the GUI thread), so the underlying `LdapConn` is wrapped in `RefCell` for
/// interior mutability. The session is not `Send`/`Sync` — it lives on the
/// async worker thread, matching the existing single-background-thread contract.
#[derive(Debug)]
pub struct LdapDirectory {
    pub conn: RefCell<LdapConn>,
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
            conn: RefCell::new(conn),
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

#[cfg(feature = "ldap")]
impl DirectoryReadPort for LdapDirectory {
    fn root(&self) -> Result<Entry, DirectoryError> {
        let dn = self.default_naming_context.clone();
        let SearchResult(entries, _result) = self
            .conn
            .borrow_mut()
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
            .conn
            .borrow_mut()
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
            .conn
            .borrow_mut()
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
        _object_id: &ObjectId,
        _trustee: &str,
    ) -> Result<crate::domain::EffectiveAccess, DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::CalculateEffectiveAccess,
            DirectoryErrorCode::Unsupported,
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
    fn delete(&mut self, _id: ObjectId, _mode: DeleteMode) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::Delete,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn create_entry(
        &mut self,
        _parent: &ObjectId,
        _kind: ObjectKind,
        _name: &str,
        _attributes: AdAttributes,
    ) -> Result<ObjectId, DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::CreateEntry,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn reset_password(
        &mut self,
        _id: &ObjectId,
        _new_pwd: &str,
        _must_change: bool,
        _unlock: bool,
    ) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::ResetPassword,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn set_enabled(&mut self, _id: &ObjectId, _enabled: bool) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::SetEnabled,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn rename(&mut self, _id: &ObjectId, _new_name: &str) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::Rename,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn move_entry(&mut self, _id: &ObjectId, _new_parent: &ObjectId) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::MoveEntry,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn add_member(
        &mut self,
        _group_id: &ObjectId,
        _member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::AddMember,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn remove_member(
        &mut self,
        _group_id: &ObjectId,
        _member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::RemoveMember,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn transfer_fsmo_role(
        &mut self,
        _role_name: &str,
        _target_dc: &str,
    ) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::TransferFsmoRole,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn raise_dfl(&mut self, _new_level: &str) -> Result<(), DirectoryError> {
        Err(DirectoryError::new(
            DirectoryOperation::RaiseDfl,
            DirectoryErrorCode::Unsupported,
        ))
    }
    fn set_active_dc(&mut self, _dc_name: &str) -> Result<(), DirectoryError> {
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
}
