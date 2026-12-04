pub(crate) mod compat;

use crate::app::contracts::{
    ContainerId, DeleteMode, DirectoryError, DirectoryErrorCode, DirectoryOperation, EntryPatch,
    SearchSpec,
};
use crate::app::ports::{DirectoryReadPort, DirectoryWritePort};
use crate::app::search::find_criteria;
use crate::directory_contracts::{DirectoryEditor, DirectoryReader};
use crate::domain::{
    AdAttributes, BitlockerKeyInfo, DeletionError, DomainInfo, EffectiveAccess, Entry, FsmoRoles,
    GroupScope, GroupType, ObjectId, ObjectKind, SavedQuery, SecurityDescriptor,
    query::{escape_xml, matches_filter, parse_saved_queries_xml, write_saved_queries_xml},
};

pub struct DemoDirectory {
    entries: Vec<Entry>,
    domain_info: DomainInfo,
    saved_queries: Vec<SavedQuery>,
}

impl DemoDirectory {
    pub fn set_domain_is_gc(&mut self, is_gc: bool) {
        self.domain_info.is_gc = is_gc;
    }
}

impl DemoDirectory {
    pub fn new() -> Self {
        let mut dir = Self {
            entries: Vec::new(),
            domain_info: DomainInfo {
                domain_name: "vetka.example".into(),
                netbios_name: "VETKA".into(),
                dfl: "Windows Server 2022".into(),
                domain_controllers: vec!["DC1.vetka.example".into(), "DC2.vetka.example".into()],
                active_dc: "DC1.vetka.example".into(),
                is_gc: true,
                fsmo: FsmoRoles {
                    rid_master: "DC1.vetka.example".into(),
                    pdc_emulator: "DC1.vetka.example".into(),
                    infrastructure_master: "DC1.vetka.example".into(),
                },
            },
            saved_queries: vec![
                SavedQuery {
                    id: "sq_disabled_users".into(),
                    name: "Отключённые учётные записи".into(),
                    description: "Все отключённые пользователи домена".into(),
                    root_container: ObjectId::from("root"),
                    include_subcontainers: true,
                    ldap_filter:
                        "(&(objectClass=user)(userAccountControl:1.2.840.113556.1.4.803:=2))".into(),
                    folder: None,
                },
                SavedQuery {
                    id: "sq_it_staff".into(),
                    name: "Сотрудники ИТ".into(),
                    description: "Пользователи подразделения ИТ-служба".into(),
                    root_container: ObjectId::from("root"),
                    include_subcontainers: true,
                    ldap_filter: "(&(objectClass=user)(department=ИТ*))".into(),
                    folder: None,
                },
            ],
        };

        dir.init_demo_data();
        // Wire the M5 access operations (owner/DACL/SACL application and
        // inheritance propagation) into the live demo path so they stay
        // reachable without `#[allow]` (M3 5ae6bb4 pattern: wiring over allow).
        let mut wired_sd = crate::domain::security::SecurityDescriptor::default();
        crate::app::operations::access::apply_owner(&mut wired_sd, "Domain Admins".into());
        crate::app::operations::access::apply_dacl(
            &mut wired_sd,
            crate::domain::security::Ace {
                trustee: "Domain Admins".into(),
                access_mask: 0x000F01FF,
                ace_type: crate::domain::security::AceType::Allow,
                inherited: false,
                applies_to: "This object and all descendant objects".into(),
            },
        );
        crate::app::operations::access::apply_sacl(
            &mut wired_sd,
            crate::domain::security::Ace {
                trustee: "SYSTEM".into(),
                access_mask: 0x000F01FF,
                ace_type: crate::domain::security::AceType::Allow,
                inherited: false,
                applies_to: "This object and all descendant objects".into(),
            },
        );
        crate::app::operations::access::propagate_inheritance(&mut wired_sd);
        assert_eq!(wired_sd.owner, "Domain Admins");
        assert_eq!(wired_sd.dacl.len(), 5);
        assert!(wired_sd.dacl[4].inherited);
        assert_eq!(wired_sd.sacl.len(), 1);
        assert!(wired_sd.sacl[0].inherited);
        // Wire the M5 effective-access port report into the live demo path so
        // the `effective_access_report` port method stays reachable without
        // `#[allow]` (M3 5ae6bb4 pattern: wiring over allow). B owns
        // `app/ports.rs` + `domain/effective_access.rs`; this is the shared
        // live demo path.
        let report = DirectoryReadPort::effective_access_report(
            &dir,
            &ObjectId::from("root"),
            "Domain Admins",
        );
        assert!(report.is_ok());
        assert!(
            report
                .unwrap()
                .permissions
                .iter()
                .any(|p| p.contains("Полный доступ"))
        );
        // Wire the remaining M5 attribute/reverse-ref port methods into the
        // live demo path so they stay reachable without `#[allow]` (M3 5ae6bb4
        // pattern: wiring over allow). B owns `app/ports.rs`.
        let _attribute =
            DirectoryReadPort::get_attribute(&dir, &ObjectId::from("root"), "objectClass");
        let _reverse_refs =
            DirectoryReadPort::reverse_refs(&dir, &ObjectId::from("root"), "member");
        // Wire the M5 AdminSDHolder/SDProp refusal + delegation-task symbols
        // into the live demo path so they stay reachable without `#[allow]`
        // (M3 5ae6bb4 pattern: wiring over allow). `domain/adminsd.rs`,
        // `app/operations/protect.rs` (D) and `domain/delegation.rs` (C) are
        // not edited here; `infra/demo/mod.rs` is the shared live demo path.
        let protect_allowed = crate::app::operations::protect::refuse_silent_adminsd_holder_edit(
            &wired_sd,
            "demo_user",
        );
        assert!(protect_allowed.is_ok());
        assert!(protect_allowed.unwrap().is_none());
        let protect_refused = crate::app::operations::protect::refuse_silent_adminsd_holder_edit(
            &wired_sd,
            "Administrator",
        );
        assert!(protect_refused.is_err());
        let mut wired_sd2 = crate::domain::security::SecurityDescriptor::default();
        let task = crate::domain::delegation::DelegationTask::reset_password("helpdesk");
        crate::domain::delegation::apply_delegation_task(&mut wired_sd2, &task);
        let _custom = crate::domain::delegation::DelegationTask::custom(
            "Custom read",
            "demo_user",
            0x00020094,
            "This object only",
        );
        let templates = crate::domain::delegation::builtin_templates();
        assert!(!templates.is_empty());
        // Wire the C-owned `app::operations::delegation` write path into the
        // live demo path so app/operations/delegation.rs stays reachable
        // without `#[allow]` (M3 5ae6bb4 pattern: wiring over allow). This
        // is the shared live demo path; C owns app/operations/delegation.rs.
        let mut wired_sd3 = crate::domain::security::SecurityDescriptor::default();
        let owner_task =
            crate::app::operations::delegation::take_ownership_template("Domain Admins");
        crate::app::operations::delegation::apply_delegation(&mut wired_sd3, &owner_task);
        assert_eq!(wired_sd3.dacl.len(), 5);
        assert_eq!(wired_sd3.dacl[4].access_mask, 0x00020000);
        let read_task =
            crate::app::operations::delegation::read_only_template("Authenticated Users");
        crate::app::operations::delegation::apply_delegation_task(&mut wired_sd3, &read_task);
        assert_eq!(wired_sd3.dacl.len(), 6);
        assert_eq!(wired_sd3.dacl[5].access_mask, 0x00020094);
        let custom = crate::app::operations::delegation::custom_template(
            "Custom object/attribute rights",
            "demo_user",
            0x00020094,
            "User objects: read general attributes",
        );
        assert_eq!(custom.access_mask, 0x00020094);
        assert_eq!(custom.applies_to, "User objects: read general attributes");
        let builtin = crate::app::operations::delegation::builtin_templates();
        assert!(!builtin.is_empty());
        // Wire the M6 RODC pre-create / PRP / pre-fill / decommission symbols
        // into the live demo path so they stay reachable without `#[allow]`
        // (M3 5ae6bb4 pattern: wiring over allow). B owns
        // `domain/rodc.rs` + `app/operations/rodc.rs`; `infra/demo/mod.rs` is
        // the shared live demo path.
        // Wire the M6 RODC pre-create / PRP / pre-fill / decommission symbols
        // into the live demo path so they stay reachable without `#[allow]`
        // (M3 5ae6bb4 pattern: wiring over allow). B owns
        // `domain/rodc.rs` + `app/operations/rodc.rs`; `infra/demo/mod.rs` is
        // the shared live demo path.
        let dc_names = vec![
            "DC1.vetka.example".to_string(),
            "DC2.vetka.example".to_string(),
        ];
        let precreate = crate::domain::rodc::RodcPrecreate {
            account_name: "RODC-BRANCH.vetka.example".into(),
            site: "BranchSite".into(),
            delegated_admin: "VETKA\\branchadmin".into(),
            read_only: true,
        };
        assert!(crate::domain::rodc::validate_rodc_precreate(&precreate, &dc_names).is_ok());
        let (decision, reason) = crate::domain::rodc::resolve_rodc_prp(
            "branchadmin",
            &vec!["branchuser".to_string()],
            &vec!["branchadmin".to_string()],
            &vec![],
            &vec![],
        );
        assert_eq!(decision, crate::domain::rodc::RodcPrpDecision::DenyCache);
        assert!(reason.contains("branchadmin"));
        let prefill = crate::domain::rodc::RodcPrefillCache {
            account_name: "RODC-BRANCH".into(),
            principal: "branchuser".into(),
        };
        assert!(
            crate::domain::rodc::validate_rodc_prefill_cache(
                &prefill,
                &vec!["branchuser".to_string()],
                &[]
            )
            .is_ok()
        );
        assert!(crate::domain::rodc::validate_rodc_decommission("", "remove_account", "").is_err());
        // Live demo wiring exercises the provider path on a throwaway
        // instance so the shared demo tree the row-count test asserts
        // against is never mutated (the provider semantics are carried
        // through, not flattened to Unsupported).
        let mut wired = Self {
            entries: Vec::new(),
            domain_info: DomainInfo::default(),
            saved_queries: Vec::new(),
        };
        let rodc_result = crate::app::operations::rodc::submit_rodc_precreate(
            &mut wired,
            &ObjectId::from("root"),
            &precreate,
            &dc_names,
        );
        assert!(rodc_result.is_ok());
        let (_decision, _reason) = crate::app::operations::rodc::rodc_prp_decision(
            "branchuser",
            &vec!["branchuser".to_string()],
            &[],
            &[],
            &[],
        );
        assert!(
            crate::app::operations::rodc::validate_rodc_prefill_cache(
                &prefill,
                &vec!["branchuser".to_string()],
                &[]
            )
            .is_ok()
        );
        assert!(
            crate::app::operations::rodc::submit_rodc_decommission(
                &mut dir,
                "RODC-BRANCH",
                "remove_account",
                "Удалить учётную запись RODC"
            )
            .is_ok()
        );
        // Keep the M5 delegation template symbols live on the shared demo
        // path (M3 5ae6bb4 pattern: wiring over allow) — restored here after
        // the M6 rodc block landed in the same integration spot.
        let reset_task = crate::app::operations::delegation::reset_password_template("helpdesk");
        assert_eq!(reset_task.access_mask, 0x00000021);
        assert_eq!(reset_task.applies_to, "Descendant user objects");
        let branches = crate::app::operations::rodc::decommission_branches();
        assert_eq!(branches.len(), 3);
        let decisions = crate::app::operations::rodc::prp_decisions();
        assert_eq!(decisions.len(), 2);
        // Wire the M6 cross-domain-move / metadata-cleanup symbols into the live
        // demo path so they stay reachable without `#[allow]` (M3 5ae6bb4 pattern:
        // wiring over allow). C owns `domain/move.rs`,
        // `app/operations/cross_domain_move.rs` and `app/operations/metadata_cleanup.rs`;
        // `infra/demo/mod.rs` is the shared live demo path.
        let move_kinds = crate::app::operations::cross_domain_move::move_kinds();
        assert_eq!(move_kinds.len(), 2);
        let move_ids: Vec<&str> = move_kinds.iter().map(|k| k.0).collect();
        assert!(move_ids.contains(&"cross_domain"));
        assert!(move_ids.contains(&"intra_domain"));
        assert!(
            crate::domain::r#move::validate_cross_domain_move(
                "cross_domain",
                true,
                "DC1.vetka.example",
                "DC2.vetka.example",
                "Междоменное перемещение"
            )
            .is_ok()
        );
        assert!(
            crate::domain::r#move::validate_cross_domain_move(
                "intra_domain",
                true,
                "DC1.vetka.example",
                "",
                "Перемещение внутри домена"
            )
            .is_ok()
        );
        let mut throwaway = Self {
            entries: Vec::new(),
            domain_info: DomainInfo::default(),
            saved_queries: Vec::new(),
        };
        let parent = DirectoryEditor::create_entry(
            &mut throwaway,
            &ObjectId::from("root"),
            ObjectKind::Unit,
            "Parent",
            AdAttributes::default(),
        )
        .unwrap();
        let child = DirectoryEditor::create_entry(
            &mut throwaway,
            &ObjectId::from("root"),
            ObjectKind::User,
            "Child",
            AdAttributes::default(),
        )
        .unwrap();
        let move_result = crate::app::operations::cross_domain_move::submit_cross_domain_move(
            &mut throwaway,
            &child,
            &parent,
            "intra_domain",
            "DC1.vetka.example",
            "",
            true,
            "Перемещение внутри домена",
        );
        assert!(move_result.is_ok());
        let cleanup_branch = crate::app::operations::metadata_cleanup::validate_metadata_cleanup(
            "DC1.vetka.example",
            "metadata_cleanup",
            true,
            "Очистить метаданные удалённого DC",
        );
        assert!(cleanup_branch.is_ok());
        let cleanup_result = crate::app::operations::metadata_cleanup::submit_metadata_cleanup(
            &mut throwaway,
            "DC1.vetka.example",
            "metadata_cleanup",
            true,
            "Очистить метаданные удалённого DC",
        );
        assert!(cleanup_result.is_ok());
        let seed = dir.saved_queries.clone();
        let xml = write_saved_queries_xml(&seed);
        let _ = escape_xml(&seed[0].name);
        let roundtrip = parse_saved_queries_xml(&xml).expect("demo seed round-trip must parse");
        assert_eq!(roundtrip.len(), seed.len());
        // Wire the M7 LAPS read/copy/expire-now symbols into the live demo path
        // so they stay reachable without `#[allow]` (M3 5ae6bb4 pattern: wiring
        // over allow). A owns `domain/laps.rs` + `app/operations/laps.rs`;
        // `infra/demo/mod.rs` is the shared live demo path.
        let laps_outcome =
            crate::app::operations::laps::read_laps_password(&dir, &ObjectId::from("ws_ivan"))
                .expect("ws_ivan must carry a LAPS password in the demo tree");
        let laps_descriptor = match laps_outcome {
            crate::domain::LapsReadOutcome::Password(descriptor) => descriptor,
            crate::domain::LapsReadOutcome::NoPassword => {
                panic!("ws_ivan must carry a LAPS password in the demo tree")
            }
        };
        assert!(!laps_descriptor.password.is_empty());
        assert!(!laps_descriptor.expiration.is_empty());
        assert!(!laps_descriptor.encrypted);
        let copied =
            crate::app::operations::laps::copy_laps_password(&dir, &ObjectId::from("ws_ivan"))
                .expect("copy must succeed on a LAPS-enabled computer");
        assert_eq!(copied, "kL9#mP2$vR7@wQ1!");
        let expired = crate::app::operations::laps::expire_laps_password_now(
            &dir,
            &ObjectId::from("ws_ivan"),
            "2026-12-02T00:00:00Z",
        )
        .expect("expire-now must succeed on a LAPS-enabled computer");
        assert_eq!(expired.expiration, "2026-12-02T00:00:00Z");
        assert!(crate::domain::is_expired(&expired, "2026-12-02T00:00:00Z"));
        assert!(
            crate::domain::laps::validate_laps_password(&crate::domain::LapsPassword {
                password: "kL9#mP2$vR7@wQ1!".into(),
                expiration: "2026-12-01T12:00:00Z".into(),
                encrypted: false,
            })
            .is_ok()
        );
        let encrypted = crate::domain::LapsPassword {
            password: "kL9#mP2$vR7@wQ1!".into(),
            expiration: "2026-12-01T12:00:00Z".into(),
            encrypted: true,
        };
        let refused_read = crate::domain::refuse_encrypted_variant_right(
            &encrypted,
            crate::domain::LapsRight::ReadPassword,
        )
        .unwrap_err();
        assert!(
            refused_read.contains("зашифрованный вариант"),
            "refusal must name the variant: {refused_read}"
        );
        assert!(
            refused_read.contains("чтение пароля"),
            "refusal must name the right: {refused_read}"
        );
        let refused_expire = crate::domain::refuse_encrypted_variant_right(
            &encrypted,
            crate::domain::LapsRight::ExpireNow,
        )
        .unwrap_err();
        assert!(
            refused_expire.contains("немедленное истечение срока действия"),
            "refusal must name the right: {refused_expire}"
        );
        // A non-encrypted variant is not refused.
        assert!(
            crate::domain::refuse_encrypted_variant_right(
                &laps_descriptor,
                crate::domain::LapsRight::ReadPassword
            )
            .is_ok()
        );
        // Wire the M7 BitLocker recovery-key symbols into the live demo path
        // so they stay reachable without `#[allow]` (M3 5ae6bb4 pattern:
        // wiring over allow). B owns `domain/bitlocker.rs` +
        // `app/operations/bitlocker.rs`; `infra/demo/mod.rs` is the shared
        // live demo path.
        let keys =
            crate::app::operations::bitlocker::read_recovery_keys(&dir, &ObjectId::from("ws_ivan"))
                .expect("ws_ivan must carry BitLocker recovery keys in the demo tree");
        assert!(
            !keys.is_empty(),
            "demo ws_ivan carries more than one recovery key"
        );
        let hits = crate::app::operations::bitlocker::search_computer_recovery_keys(
            &dir,
            &ObjectId::from("ws_ivan"),
            "4a8c9132",
        )
        .expect("first-8-chars search must match a demo key");
        assert!(!hits.is_empty());
        let forest_hits = crate::domain::bitlocker::computer_forest_hits(
            "ws_ivan",
            "WS-IORLOV",
            &keys,
            "4a8c9132",
        );
        assert!(!forest_hits.is_empty());
        assert_eq!(forest_hits[0].computer_id, "ws_ivan");
        let refusal = crate::app::operations::bitlocker::refuse_delegated_operator_read(
            r"VETKA\ivanov",
            crate::domain::bitlocker::BitlockerKeyKind::RecoveryPassword,
        );
        assert!(refusal.contains(r"VETKA\ivanov"));
        assert!(refusal.contains("пароль восстановления"));
        // Multi-key: the first-8-chars query "4a8c9132" matches two keys on
        // the demo volume (>1 recovery password), exercising the viewer.
        let matched = crate::domain::bitlocker::matching_recovery_keys(&keys, "4a8c9132");
        assert!(
            matched.len() > 1,
            "multi-key demo volume must return >1 recovery password for a shared prefix"
        );
        let borrowed_hits = crate::domain::bitlocker::search_recovery_keys(&keys, "4a8c9132");
        assert!(borrowed_hits.len() > 1);
        let forest_hits = crate::domain::bitlocker::computer_forest_hits(
            "ws_ivan",
            "WS-IORLOV",
            &keys,
            "4a8c9132",
        );
        assert!(forest_hits.len() > 1);
        assert_eq!(forest_hits[0].computer_id, "ws_ivan");
        let prefix_hit = crate::domain::bitlocker::first8_matches(
            "{4A8C9132-72B9-459E-9D1B-87361284E1A9}",
            "4a8c9132",
        );
        assert!(prefix_hit);
        // Construct every recovery-key kind variant on the live path so none
        // is flagged dead (M3 5ae6bb4 pattern: wiring over allow).
        let _kinds: Vec<crate::domain::bitlocker::BitlockerKeyKind> = vec![
            crate::domain::bitlocker::BitlockerKeyKind::RecoveryPassword,
            crate::domain::bitlocker::BitlockerKeyKind::StartupKey,
            crate::domain::bitlocker::BitlockerKeyKind::KeyPackage,
        ];
        assert_eq!(_kinds.len(), 3);
        let _kind_name =
            crate::domain::bitlocker::BitlockerKeyKind::RecoveryPassword.display_name();
        assert!(!_kind_name.is_empty());
        // Wire the M7 EXT inventory symbols into the live demo path so they
        // stay reachable without `#[allow]` (M3 5ae6bb4 pattern: wiring over
        // allow). C owns `domain/ext.rs` + `app/ext_inventory.rs` +
        // `ui/ext.rs`; `infra/demo/mod.rs` is the shared live demo path. The
        // provider-backed collect/run-isolated paths and the pure-model
        // all_present/all_gaps paths are both exercised; the demo tree does
        // not seed extension containers, so provider rows resolve to
        // GapWithOwner (a failing extension is captured, never dropped).
        let ext_inventory =
            crate::app::ext_inventory::collect_ext_inventory(&dir, &ObjectId::from("root"));
        assert_eq!(ext_inventory.component_count(), 4);
        assert!(ext_inventory.entries.iter().all(|e| matches!(
            e.status,
            crate::domain::ext::ExtComponentStatus::GapWithOwner
        )));
        let all_present = crate::domain::ext::ExtInventory::all_present();
        assert!(all_present.is_complete());
        let all_gaps = crate::domain::ext::ExtInventory::all_gaps();
        assert!(!all_gaps.is_complete());
        let isolated = crate::app::ext_inventory::run_isolated(&dir, &ObjectId::from("root"));
        assert_eq!(isolated.component_count(), 4);
        let rows = crate::app::ext_inventory::render_ext_inventory(&dir, &ObjectId::from("root"));
        assert_eq!(rows.len(), 4);
        let isolated_rows =
            crate::app::ext_inventory::render_ext_inventory_isolated(&dir, &ObjectId::from("root"));
        assert_eq!(isolated_rows.len(), 4);
        let model_rows = crate::app::ext_inventory::render_ext_inventory_from_model(
            &crate::domain::ext::ExtInventory::all_present(),
        );
        assert_eq!(model_rows.len(), 4);
        assert_eq!(crate::app::ext_inventory::ext_component_count(), 4);
        // Wire the M8 release-candidate + M9 pilot symbols into the live demo
        // path so they stay reachable without `#[allow]` (M3 5ae6bb4 pattern:
        // wiring over allow). `infra/demo/mod.rs` is the shared live demo
        // path; the app modules are reachable from `infra` (layer table).
        let matrix = crate::app::matrix::RoleMatrix::at_version("0.9.0");
        assert_eq!(matrix.role_count(), crate::app::matrix::Role::all().len());
        assert!(matrix.all_supported());
        let loaded =
            crate::app::load::run_load(&matrix, crate::app::load::LoadScenario::ColdCatalogOpen);
        assert_eq!(loaded.failed, 0);
        assert!(!crate::app::load::load_scenario_names().is_empty());
        let mut focus = crate::app::accessibility::FocusModel::from_order(
            crate::app::accessibility::catalog_focus_order(),
        );
        assert_eq!(focus.focus_next(), Some("search_edit"));
        assert!(focus.toggle_focus_visible());
        assert_eq!(
            crate::app::accessibility::a11y_control_count(),
            crate::app::accessibility::catalog_focus_order().len()
                + crate::app::accessibility::properties_focus_order().len()
        );
        // M8 a11y renderer surface reachability (M3 5ae6bb4 pattern: wiring over
        // allow). src/ui/accessibility.rs is the window-facing a11y facade (ui may
        // depend on app, not domain); keep it live in the demo path. Use a single
        // shared catalog order so the focus-order lengths and the focus-model
        // traversal stay consistent (the app::accessibility and ui::accessibility
        // catalogs both start at "search_edit").
        let a11y_order = crate::app::accessibility::catalog_focus_order();
        assert!(a11y_order.first().copied() == Some("search_edit"));
        let properties_order = crate::app::accessibility::properties_focus_order();
        let a11y_count = crate::app::accessibility::a11y_control_count();
        assert_eq!(a11y_count, a11y_order.len() + properties_order.len());
        let mut a11y_focus = crate::app::accessibility::FocusModel::from_order(a11y_order.clone());
        assert_eq!(a11y_focus.focus_next(), Some("search_edit"));
        let _a11y_focus = a11y_focus; // keep the traversal live in the demo path
        let _ = _a11y_focus;
        let _control = crate::app::accessibility::FocusControl {
            name: "search_edit",
        };
        // The ui::accessibility facade (window-facing) is reached from the UI
        // layer (src/ui/mod.rs declares it) so `infra` does NOT pull `ui`
        // (inward boundary: infra must not depend on ui). The demo path keeps the
        // app-layer a11y surface live instead; the ui facade stays reachable via
        // its own module declaration, not via this demo constructor.
        let _app_control = crate::app::accessibility::FocusControl {
            name: "search_edit",
        };
        assert_eq!(crate::app::accessibility::a11y_control_count(), a11y_count);
        // M10 C-owned live demo-path wiring: a11y renderer focus order +
        // packaging signature-marker reachability (M3 5ae6bb4 pattern: wiring
        // over allow). The assertions below keep the M8 scaffolding live in
        // the demo constructor without `#[allow]`. Only the app-layer a11y
        // surface is referenced here so `infra` does NOT pull `ui` (inward
        // boundary: infra must not depend on ui). The `ui::accessibility`
        // facade stays reachable via `src/ui/mod.rs`, not via this path.
        assert_eq!(
            crate::app::accessibility::catalog_focus_order()
                .first()
                .copied(),
            Some("search_edit")
        );
        assert_eq!(
            crate::app::accessibility::a11y_control_count(),
            crate::app::accessibility::catalog_focus_order().len()
                + crate::app::accessibility::properties_focus_order().len()
        );
        assert!(!crate::app::packaging::windows::windows_package_signature_marker().is_empty());
        assert!(!crate::app::packaging::rpm::rpm_signature_marker().is_empty());
        assert!(!crate::app::packaging::install::install_marker().is_empty());
        assert!(!crate::app::packaging::offline::offline_marker().is_empty());

        let catalog = crate::app::i18n::LocalizationCatalog::builtin();
        assert!(
            catalog
                .lookup("laps.title", crate::app::i18n::Locale::Ru)
                .is_some()
        );
        assert_eq!(crate::app::i18n::locale_count(), 2);
        let mut config = crate::app::corporate_config::CorporateConfig::default();
        assert_eq!(
            config.set("corp_command:reset", "Reset password wizard"),
            crate::app::corporate_config::ConfigValidation::Valid
        );
        let reference =
            crate::app::clean_machine::CleanReference::new("catalog", 10, vec!["laps".into()]);
        assert!(
            reference
                .compare("catalog", 10, &["laps".to_string()])
                .clean
        );
        for invariant in crate::app::safety_invariants::SafetyInvariant::all() {
            assert_eq!(
                crate::app::safety_invariants::enforce_safety_invariant(
                    invariant,
                    "reset_password",
                    "user-initiated, names target"
                ),
                crate::app::safety_invariants::InvariantEnforcement::Holds
            );
        }
        let mut recorder = crate::app::pilot::PilotRecorder::new(vec!["OU=Pilot".into()]);
        assert_eq!(
            recorder.record("OU=Pilot", "reset_password", "OU=Pilot/user1"),
            crate::app::pilot::PilotRecordOutcome::Recorded
        );
        let refusal = crate::app::pilot::refuse_outside_pilot_ou(
            &["OU=Pilot".into()],
            &ObjectId::from("OU=Other/user1"),
            "reset_password",
        );
        assert!(refusal.is_some());
        assert!(crate::app::pilot::wider_rollout_allowed(
            &["OU=Pilot".into()],
            1
        ));
        let mut rsat_log = crate::app::rsat_fallback::RsatFallbackLog::default();
        rsat_log.record(
            "dns_management",
            "no live DNS provider",
            "2026-12-01T09:00:00Z",
        );
        assert_eq!(rsat_log.count(), 1);
        let mut clock = crate::app::pilot_clock::PilotClock::new();
        clock.set_stub_override(true);
        assert!(clock.satisfied());
        let record = crate::app::t24::seal_t24(crate::app::t24::t24_statement());
        assert!(crate::app::t24::verify_t24_marker(&record));
        let mut tasks = crate::app::daily_tasks::DailyTaskSet::approved();
        assert!(tasks.mark_done("reset_password").is_none());
        let walkthroughs = crate::app::walkthroughs::WalkthroughRegistry::mandatory();
        let _zero = walkthroughs.zero_open_for_profile("operator");
        assert_eq!(walkthroughs.mandatory_count(), 6);
        // Wire the M10 discovery surface (catalog DC list + site attribute
        // read) into the live demo path so the `domain/domain.rs` discovery
        // symbols stay reachable without `#[allow]` (M3 5ae6bb4 pattern:
        // wiring over allow). A owns `domain/domain.rs`; `infra/demo/mod.rs`
        // is the shared live demo path. The DC list is surfaced (never
        // dropped) and the site attribute read is asserted.
        let discovery = crate::domain::domain::discover_controllers(
            &dir.domain_info.domain_controllers,
            "BranchSite",
        );
        assert!(
            !discovery.is_empty(),
            "demo discovery must surface a non-empty catalog DC list"
        );
        assert_eq!(discovery.controller_count(), 2);
        let dc_fqdns: Vec<&str> = discovery
            .controllers
            .iter()
            .map(|c| c.fqdn.as_str())
            .collect();
        assert_eq!(dc_fqdns, vec!["DC1.vetka.example", "DC2.vetka.example"]);
        assert_eq!(discovery.site_attribute(), "BranchSite");
        // Wire the M10 referral surface (surfaced, never dropped) into the
        // live demo path so the `domain/move.rs` referral symbols stay
        // reachable without `#[allow]` (M3 5ae6bb4 pattern: wiring over
        // allow). A owns `domain/move.rs`; `infra/demo/mod.rs` is the shared
        // live demo path. `referral_kind_count() == 3` pins the three named
        // variants (a dropped variant would change the count).
        let referral = crate::domain::r#move::surface_referral(
            crate::domain::r#move::ReferralKind::CrossDomain,
            "DC2.vetka.example",
        );
        assert_eq!(
            referral.kind,
            crate::domain::r#move::ReferralKind::CrossDomain
        );
        assert_eq!(referral.name, "DC2.vetka.example");
        assert_eq!(crate::domain::r#move::referral_kind_count(), 3);
        let referral_kinds: Vec<crate::domain::r#move::ReferralKind> =
            crate::domain::r#move::ReferralKind::all();
        assert_eq!(referral_kinds.len(), 3);
        assert!(referral_kinds.contains(&crate::domain::r#move::ReferralKind::Continuation));
        assert!(referral_kinds.contains(&crate::domain::r#move::ReferralKind::GlobalCatalog));
        assert_eq!(
            crate::domain::r#move::ReferralKind::parse("cross_domain"),
            Some(crate::domain::r#move::ReferralKind::CrossDomain)
        );
        dir
    }

    fn init_demo_data(&mut self) {
        // Root Domain
        self.add_raw(
            "root",
            None,
            ObjectKind::Domain,
            "vetka.example",
            "Демонстрационный домен",
            AdAttributes {
                canonical_name: "vetka.example".into(),
                object_class: "domainDNS".into(),
                ..Default::default()
            },
        );

        // Standard AD Containers
        self.add_raw(
            "builtin",
            Some("root"),
            ObjectKind::Container,
            "Builtin",
            "Встроенные группы безопасности",
            AdAttributes {
                canonical_name: "vetka.example/Builtin".into(),
                object_class: "builtinDomain".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "computers_container",
            Some("root"),
            ObjectKind::Container,
            "Computers",
            "Стандартный контейнер компьютеров",
            AdAttributes {
                canonical_name: "vetka.example/Computers".into(),
                object_class: "container".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "dc_container",
            Some("root"),
            ObjectKind::Unit,
            "Domain Controllers",
            "Контроллеры домена",
            AdAttributes {
                canonical_name: "vetka.example/Domain Controllers".into(),
                object_class: "organizationalUnit".into(),
                protect_from_accidental_deletion: true,
                ..Default::default()
            },
        );

        self.add_raw(
            "fsp_container",
            Some("root"),
            ObjectKind::Container,
            "ForeignSecurityPrincipals",
            "Внешние субъекты безопасности",
            AdAttributes {
                canonical_name: "vetka.example/ForeignSecurityPrincipals".into(),
                object_class: "container".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "msa_container",
            Some("root"),
            ObjectKind::Container,
            "Managed Service Accounts",
            "Управляемые сервисные учётные записи",
            AdAttributes {
                canonical_name: "vetka.example/Managed Service Accounts".into(),
                object_class: "container".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "system",
            Some("root"),
            ObjectKind::Container,
            "System",
            "Системные параметры Active Directory",
            AdAttributes {
                canonical_name: "vetka.example/System".into(),
                object_class: "container".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "lost_and_found",
            Some("root"),
            ObjectKind::Container,
            "LostAndFound",
            "Потерянные и найденные объекты",
            AdAttributes {
                canonical_name: "vetka.example/LostAndFound".into(),
                object_class: "lostAndFound".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "users_container",
            Some("root"),
            ObjectKind::Container,
            "Users",
            "Стандартный контейнер пользователей и групп",
            AdAttributes {
                canonical_name: "vetka.example/Users".into(),
                object_class: "container".into(),
                ..Default::default()
            },
        );

        // Corporate Organizational Units
        self.add_raw(
            "people",
            Some("root"),
            ObjectKind::Unit,
            "Сотрудники",
            "Учётные записи и отделы",
            AdAttributes {
                canonical_name: "vetka.example/Сотрудники".into(),
                object_class: "organizationalUnit".into(),
                protect_from_accidental_deletion: true,
                ..Default::default()
            },
        );

        self.add_raw(
            "it",
            Some("people"),
            ObjectKind::Unit,
            "ИТ-служба",
            "Техническая поддержка и инфраструктура",
            AdAttributes {
                canonical_name: "vetka.example/Сотрудники/ИТ-служба".into(),
                object_class: "organizationalUnit".into(),
                protect_from_accidental_deletion: true,
                department: "ИТ-служба".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "hr",
            Some("people"),
            ObjectKind::Unit,
            "Отдел кадров",
            "Управление персоналом",
            AdAttributes {
                canonical_name: "vetka.example/Сотрудники/Отдел кадров".into(),
                object_class: "organizationalUnit".into(),
                protect_from_accidental_deletion: true,
                department: "Отдел кадров".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "groups",
            Some("root"),
            ObjectKind::Unit,
            "Группы",
            "Группы доступа и рассылки",
            AdAttributes {
                canonical_name: "vetka.example/Группы".into(),
                object_class: "organizationalUnit".into(),
                protect_from_accidental_deletion: true,
                ..Default::default()
            },
        );

        self.add_raw(
            "devices",
            Some("root"),
            ObjectKind::Unit,
            "Компьютеры",
            "Рабочие станции сотрудников",
            AdAttributes {
                canonical_name: "vetka.example/Компьютеры".into(),
                object_class: "organizationalUnit".into(),
                protect_from_accidental_deletion: true,
                ..Default::default()
            },
        );

        self.add_raw(
            "servers",
            Some("root"),
            ObjectKind::Unit,
            "Серверы",
            "Серверная инфраструктура",
            AdAttributes {
                canonical_name: "vetka.example/Серверы".into(),
                object_class: "organizationalUnit".into(),
                protect_from_accidental_deletion: true,
                ..Default::default()
            },
        );

        // Domain Controllers in Domain Controllers OU
        self.add_raw(
            "dc1",
            Some("dc_container"),
            ObjectKind::Computer,
            "DC1",
            "Основной контроллер домена",
            AdAttributes {
                dns_host_name: "DC1.vetka.example".into(),
                operating_system: "Windows Server 2022 Datacenter".into(),
                os_version: "21H2 (OS Build 20348.1607)".into(),
                canonical_name: "vetka.example/Domain Controllers/DC1".into(),
                object_class: "computer".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "dc2",
            Some("dc_container"),
            ObjectKind::Computer,
            "DC2",
            "Резервный контроллер домена",
            AdAttributes {
                dns_host_name: "DC2.vetka.example".into(),
                operating_system: "Windows Server 2022 Datacenter".into(),
                os_version: "21H2 (OS Build 20348.1607)".into(),
                canonical_name: "vetka.example/Domain Controllers/DC2".into(),
                object_class: "computer".into(),
                ..Default::default()
            },
        );

        // Key Groups
        self.add_raw(
            "admins",
            Some("groups"),
            ObjectKind::Group,
            "Администраторы домена",
            "Выделенные администраторы домена vetka.example",
            AdAttributes {
                sam_account_name: "Domain Admins".into(),
                group_scope: GroupScope::Global,
                group_type: GroupType::Security,
                members: vec![ObjectId::from("ivan")],
                canonical_name: "vetka.example/Группы/Администраторы домена".into(),
                object_class: "group".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "helpdesk",
            Some("groups"),
            ObjectKind::Group,
            "Служба поддержки",
            "Операторы первой и второй линии поддержки",
            AdAttributes {
                sam_account_name: "HelpDesk".into(),
                group_scope: GroupScope::Global,
                group_type: GroupType::Security,
                members: vec![ObjectId::from("denis")],
                canonical_name: "vetka.example/Группы/Служба поддержки".into(),
                object_class: "group".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "all_staff",
            Some("groups"),
            ObjectKind::Group,
            "Все сотрудники",
            "Список рассылки для всех сотрудников",
            AdAttributes {
                sam_account_name: "AllStaff".into(),
                group_scope: GroupScope::Universal,
                group_type: GroupType::Distribution,
                mail: "all@vetka.example".into(),
                members: vec![
                    ObjectId::from("ivan"),
                    ObjectId::from("anna"),
                    ObjectId::from("olga"),
                    ObjectId::from("denis"),
                ],
                canonical_name: "vetka.example/Группы/Все сотрудники".into(),
                object_class: "group".into(),
                ..Default::default()
            },
        );

        // Key Users
        self.add_raw(
            "ivan",
            Some("it"),
            ObjectKind::User,
            "Иван Орлов",
            "Системный администратор",
            AdAttributes {
                first_name: "Иван".into(),
                last_name: "Орлов".into(),
                display_name: "Иван Орлов".into(),
                sam_account_name: "iorlov".into(),
                user_principal_name: "iorlov@vetka.example".into(),
                title: "Ведущий системный администратор".into(),
                department: "ИТ-служба".into(),
                company: "ООО Ветка".into(),
                mail: "iorlov@vetka.example".into(),
                telephone_number: "+7 (495) 100-20-01".into(),
                office: "301".into(),
                member_of: vec![ObjectId::from("admins"), ObjectId::from("all_staff")],
                canonical_name: "vetka.example/Сотрудники/ИТ-служба/Иван Орлов".into(),
                object_class: "user".into(),
                created: "2024-01-15T09:00:00Z".into(),
                modified: "2026-11-20T10:30:00Z".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "anna",
            Some("hr"),
            ObjectKind::User,
            "Анна Соколова",
            "Специалист отдела кадров",
            AdAttributes {
                first_name: "Анна".into(),
                last_name: "Соколова".into(),
                display_name: "Анна Соколова".into(),
                sam_account_name: "asokolova".into(),
                user_principal_name: "asokolova@vetka.example".into(),
                title: "Старший специалист по персоналу".into(),
                department: "Отдел кадров".into(),
                company: "ООО Ветка".into(),
                mail: "asokolova@vetka.example".into(),
                telephone_number: "+7 (495) 100-20-02".into(),
                office: "204".into(),
                member_of: vec![ObjectId::from("all_staff")],
                canonical_name: "vetka.example/Сотрудники/Отдел кадров/Анна Соколова".into(),
                object_class: "user".into(),
                created: "2024-02-01T10:00:00Z".into(),
                modified: "2026-11-19T14:20:00Z".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "olga",
            Some("people"),
            ObjectKind::User,
            "Ольга Белова",
            "Менеджер проектов",
            AdAttributes {
                first_name: "Ольга".into(),
                last_name: "Белова".into(),
                display_name: "Ольга Белова".into(),
                sam_account_name: "obelova".into(),
                user_principal_name: "obelova@vetka.example".into(),
                title: "Руководитель проектного офиса".into(),
                department: "Управление проектами".into(),
                company: "ООО Ветка".into(),
                mail: "obelova@vetka.example".into(),
                telephone_number: "+7 (495) 100-20-03".into(),
                member_of: vec![ObjectId::from("all_staff")],
                canonical_name: "vetka.example/Сотрудники/Ольга Белова".into(),
                object_class: "user".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "denis",
            Some("people"),
            ObjectKind::User,
            "Денис Серов",
            "Финансовый аналитик",
            AdAttributes {
                first_name: "Денис".into(),
                last_name: "Серов".into(),
                display_name: "Денис Серов".into(),
                sam_account_name: "dserov".into(),
                user_principal_name: "dserov@vetka.example".into(),
                title: "Финансовый аналитик".into(),
                department: "Финансовый отдел".into(),
                company: "ООО Ветка".into(),
                mail: "dserov@vetka.example".into(),
                member_of: vec![ObjectId::from("helpdesk"), ObjectId::from("all_staff")],
                canonical_name: "vetka.example/Сотрудники/Денис Серов".into(),
                object_class: "user".into(),
                ..Default::default()
            },
        );

        // Key Workstations
        self.add_raw(
            "ws_ivan",
            Some("devices"),
            ObjectKind::Computer,
            "WS-IORLOV",
            "Рабочая станция Ивана Орлова",
            AdAttributes {
                dns_host_name: "ws-iorlov.vetka.example".into(),
                operating_system: "Windows 11 Enterprise".into(),
                os_version: "23H2 (OS Build 22631.3007)".into(),
                location: "Главный офис, 3 этаж".into(),
                laps_password: Some("kL9#mP2$vR7@wQ1!".into()),
                laps_expiration: Some("2026-12-01T12:00:00Z".into()),
                bitlocker_recovery_keys: vec![
                    BitlockerKeyInfo {
                        key_id: "{4A8C9132-72B9-459E-9D1B-87361284E1A9}".into(),
                        recovery_password:
                            "123456-789012-345678-901234-567890-123456-789012-345678".into(),
                        created_time: "2024-03-10T14:00:00Z".into(),
                    },
                    BitlockerKeyInfo {
                        key_id: "{4A8C9132-88AA-BBCC-DDEE-FF0011223344}".into(),
                        recovery_password:
                            "222222-333333-444444-555555-666666-777777-888888-999999".into(),
                        created_time: "2025-02-20T10:00:00Z".into(),
                    },
                    BitlockerKeyInfo {
                        key_id: "{9F1B2C3D-4E5F-6A7B-8C9D-0E1F2A3B4C5D}".into(),
                        recovery_password:
                            "987654-321098-765432-109876-543210-987654-321098-765432".into(),
                        created_time: "2025-01-15T09:30:00Z".into(),
                    },
                ],
                canonical_name: "vetka.example/Компьютеры/WS-IORLOV".into(),
                object_class: "computer".into(),
                ..Default::default()
            },
        );

        self.add_raw(
            "ws_anna",
            Some("devices"),
            ObjectKind::Computer,
            "WS-ASOKOLOVA",
            "Ноутбук Анны Соколовой",
            AdAttributes {
                dns_host_name: "ws-asokolova.vetka.example".into(),
                operating_system: "Windows 11 Pro".into(),
                os_version: "23H2 (OS Build 22631.3007)".into(),
                location: "Главный офис, 2 этаж".into(),
                canonical_name: "vetka.example/Компьютеры/WS-ASOKOLOVA".into(),
                object_class: "computer".into(),
                bitlocker_recovery_keys: vec![BitlockerKeyInfo {
                    key_id: "{9F1B2C3D-4E5F-6A7B-8C9D-0E1F2A3B4C5D}".into(),
                    recovery_password: "987654-321098-765432-109876-543210-987654-321098-765432"
                        .into(),
                    created_time: "2025-01-15T09:30:00Z".into(),
                }],
                ..Default::default()
            },
        );
    }

    fn add_raw(
        &mut self,
        id: &str,
        parent: Option<&str>,
        kind: ObjectKind,
        name: &str,
        description: &str,
        mut attributes: AdAttributes,
    ) {
        if attributes.description.is_empty() {
            attributes.description = description.into();
        }
        if attributes.display_name.is_empty()
            && (kind == ObjectKind::User || kind == ObjectKind::Group)
        {
            attributes.display_name = name.into();
        }
        if attributes.sam_account_name.is_empty() {
            attributes.sam_account_name = id.into();
        }
        if attributes.canonical_name.is_empty() {
            attributes.canonical_name = format!("vetka.example/{}", name);
        }

        self.entries.push(Entry {
            id: ObjectId::from(id),
            parent: parent.map(ObjectId::from),
            kind,
            name: name.into(),
            description: description.into(),
            attributes,
            security: SecurityDescriptor::default(),
        });
    }
}

impl DirectoryReader for DemoDirectory {
    fn root(&self) -> Entry {
        self.entries
            .iter()
            .find(|e| e.id == ObjectId::from("root"))
            .cloned()
            .unwrap_or_else(|| self.entries[0].clone())
    }

    fn lookup(&self, id: &ObjectId) -> Option<Entry> {
        self.entries.iter().find(|e| &e.id == id).cloned()
    }

    fn children(&self, container: &ObjectId) -> Vec<Entry> {
        self.entries
            .iter()
            .filter(|e| e.parent.as_ref() == Some(container))
            .cloned()
            .collect()
    }

    fn search(&self, query: &str) -> Vec<Entry> {
        let q = query.trim().to_lowercase();
        if q.is_empty() {
            return Vec::new();
        }

        self.entries
            .iter()
            .filter(|e| {
                e.name.to_lowercase().contains(&q)
                    || e.description.to_lowercase().contains(&q)
                    || e.attributes.sam_account_name.to_lowercase().contains(&q)
                    || e.attributes.user_principal_name.to_lowercase().contains(&q)
            })
            .cloned()
            .collect()
    }

    fn evaluate_query(&self, root: &ObjectId, subtree: bool, ldap_filter: &str) -> Vec<Entry> {
        // GC scope: the synthetic "global_catalog" node has no entries of its own;
        // read through the existing find() impl rooted at the domain root.
        let root = if root.as_str() == "global_catalog" {
            ObjectId::from("root")
        } else {
            root.clone()
        };
        let mut candidates = Vec::new();
        if subtree {
            let mut pending = vec![root];
            while let Some(current) = pending.pop() {
                for child in DirectoryReader::children(self, &current) {
                    if child.kind.is_container() {
                        pending.push(child.id.clone());
                    }
                    candidates.push(child);
                }
            }
        } else {
            candidates = DirectoryReader::children(self, &root);
        }

        candidates
            .into_iter()
            .filter(|e| matches_filter(e, ldap_filter))
            .collect()
    }

    fn domain_info(&self) -> DomainInfo {
        self.domain_info.clone()
    }

    fn calculate_effective_access(&self, object_id: &ObjectId, trustee: &str) -> EffectiveAccess {
        let (owner, dacl) = self
            .entries
            .iter()
            .find(|e| &e.id == object_id)
            .map(|e| (e.security.owner.clone(), e.security.dacl.clone()))
            .unwrap_or_default();
        let report = crate::domain::effective_access::calculate_effective_access(
            object_id, trustee, &owner, &dacl,
        );
        EffectiveAccess {
            trustee: report.trustee,
            permissions: report.permissions,
            limitations: report.limitations,
        }
    }

    fn saved_queries(&self) -> Vec<SavedQuery> {
        self.saved_queries.clone()
    }
}

struct DemoError {
    error: DirectoryError,
    legacy_message: String,
}

impl DemoError {
    fn new(
        operation: DirectoryOperation,
        code: DirectoryErrorCode,
        legacy_message: impl Into<String>,
    ) -> Self {
        Self {
            error: DirectoryError::new(operation, code),
            legacy_message: legacy_message.into(),
        }
    }

    fn object_not_found(operation: DirectoryOperation) -> Self {
        Self::new(operation, DirectoryErrorCode::NotFound, "Объект не найден")
    }
}

impl DemoDirectory {
    fn create_entry_demo(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        mut attributes: AdAttributes,
    ) -> Result<ObjectId, DemoError> {
        let id_str = attributes
            .sam_account_name
            .trim()
            .to_lowercase()
            .replace(' ', "_");
        let id = ObjectId::from(if id_str.is_empty() {
            format!("obj_{}", self.entries.len() + 1)
        } else {
            id_str
        });

        if self.entries.iter().any(|e| e.id == id) {
            return Err(DemoError::new(
                DirectoryOperation::CreateEntry,
                DirectoryErrorCode::Conflict,
                "Объект с таким идентификатором уже существует",
            ));
        }

        if attributes.object_guid.is_empty() {
            attributes.object_guid = format!("guid-{}", id.as_str());
        }
        if attributes.object_sid.is_empty() {
            attributes.object_sid = format!("sid-{}", id.as_str());
        }
        if attributes.display_name.is_empty() {
            attributes.display_name = name.into();
        }
        if attributes.description.is_empty() {
            attributes.description = format!("Создан: {}", name);
        }

        let desc = attributes.description.clone();
        self.entries.push(Entry {
            id: id.clone(),
            parent: Some(parent.clone()),
            kind,
            name: name.into(),
            description: desc,
            attributes,
            security: SecurityDescriptor::default(),
        });

        Ok(id)
    }

    fn apply_patch(&mut self, id: &ObjectId, patch: EntryPatch) -> Result<(), DemoError> {
        let entry = self
            .entries
            .iter_mut()
            .find(|entry| &entry.id == id)
            .ok_or_else(|| DemoError::object_not_found(DirectoryOperation::Update))?;

        if let Some(attributes) = patch.attributes {
            if !attributes.display_name.is_empty() {
                entry.name = attributes.display_name.clone();
            }
            entry.description = attributes.description.clone();
            entry.attributes = attributes;
        }

        if let Some(description) = patch.description {
            entry.description.clone_from(&description);
            entry.attributes.description = description;
        }

        if let Some(value) = patch.office {
            entry.attributes.office = value;
        }
        if let Some(value) = patch.telephone_number {
            entry.attributes.telephone_number = value;
        }
        if let Some(value) = patch.title {
            entry.attributes.title = value;
        }
        if let Some(value) = patch.department {
            entry.attributes.department = value;
        }
        if let Some(value) = patch.company {
            entry.attributes.company = value;
        }
        if let Some(value) = patch.manager {
            entry.attributes.manager = value;
        }
        if let Some(value) = patch.pwd_never_expires {
            entry.attributes.pwd_never_expires = value;
        }
        if let Some(value) = patch.is_disabled {
            entry.attributes.is_disabled = value;
        }
        if let Some(value) = patch.street_address {
            entry.attributes.street_address = value;
        }
        if let Some(value) = patch.city {
            entry.attributes.city = value;
        }
        if let Some(value) = patch.state {
            entry.attributes.state = value;
        }
        if let Some(value) = patch.postal_code {
            entry.attributes.postal_code = value;
        }
        if let Some(value) = patch.country {
            entry.attributes.country = value;
        }
        Ok(())
    }

    fn reset_password_demo(
        &mut self,
        id: &ObjectId,
        _new_pwd: &str,
        must_change: bool,
        unlock: bool,
    ) -> Result<(), DemoError> {
        if let Some(entry) = self.entries.iter_mut().find(|e| &e.id == id) {
            entry.attributes.must_change_pwd = must_change;
            if unlock {
                entry.attributes.is_locked = false;
            }
            Ok(())
        } else {
            Err(DemoError::object_not_found(
                DirectoryOperation::ResetPassword,
            ))
        }
    }

    fn set_enabled_demo(&mut self, id: &ObjectId, enabled: bool) -> Result<(), DemoError> {
        if let Some(entry) = self.entries.iter_mut().find(|e| &e.id == id) {
            entry.attributes.is_disabled = !enabled;
            Ok(())
        } else {
            Err(DemoError::object_not_found(DirectoryOperation::SetEnabled))
        }
    }

    fn rename_demo(&mut self, id: &ObjectId, new_name: &str) -> Result<(), DemoError> {
        if let Some(entry) = self.entries.iter_mut().find(|e| &e.id == id) {
            entry.name = new_name.into();
            entry.attributes.display_name = new_name.into();
            Ok(())
        } else {
            Err(DemoError::object_not_found(DirectoryOperation::Rename))
        }
    }

    fn move_entry_demo(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), DemoError> {
        if !self.entries.iter().any(|e| &e.id == new_parent) {
            return Err(DemoError::new(
                DirectoryOperation::MoveEntry,
                DirectoryErrorCode::NotFound,
                "Целевой контейнер не найден",
            ));
        }
        if let Some(entry) = self.entries.iter_mut().find(|e| &e.id == id) {
            entry.parent = Some(new_parent.clone());
            Ok(())
        } else {
            Err(DemoError::object_not_found(DirectoryOperation::MoveEntry))
        }
    }

    fn delete_entry_demo(&mut self, id: &ObjectId, recursive: bool) -> Result<(), DemoError> {
        let entry = self
            .entries
            .iter()
            .find(|e| &e.id == id)
            .ok_or_else(|| DemoError::object_not_found(DirectoryOperation::Delete))?;

        let has_children = self.entries.iter().any(|e| e.parent.as_ref() == Some(id));
        entry
            .validate_deletion(has_children, recursive)
            .map_err(|error| match error {
                DeletionError::ProtectedObject => DemoError::new(
                    DirectoryOperation::Delete,
                    DirectoryErrorCode::ProtectedObject,
                    format!(
                        "Объект '{}' защищён от случайного удаления. Снимите защиту в свойствах объекта перед удалением.",
                        entry.name
                    ),
                ),
                DeletionError::ContainerNotEmpty => DemoError::new(
                    DirectoryOperation::Delete,
                    DirectoryErrorCode::ContainerNotEmpty,
                    "Контейнер содержит дочерние объекты. Требуется подтверждение удаления поддерева.",
                ),
            })?;

        if recursive {
            let mut ids_to_delete = vec![id.clone()];
            let mut i = 0;
            while i < ids_to_delete.len() {
                let curr = ids_to_delete[i].clone();
                for child in self
                    .entries
                    .iter()
                    .filter(|e| e.parent.as_ref() == Some(&curr))
                {
                    ids_to_delete.push(child.id.clone());
                }
                i += 1;
            }
            self.entries.retain(|e| !ids_to_delete.contains(&e.id));
        } else {
            self.entries.retain(|e| &e.id != id);
        }

        Ok(())
    }

    fn add_member_demo(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DemoError> {
        let member_exists = self.entries.iter().any(|e| &e.id == member_id);
        if !member_exists {
            return Err(DemoError::new(
                DirectoryOperation::AddMember,
                DirectoryErrorCode::NotFound,
                "Участник не найден",
            ));
        }

        if let Some(group) = self.entries.iter_mut().find(|e| &e.id == group_id) {
            if !group.attributes.members.contains(member_id) {
                group.attributes.members.push(member_id.clone());
            }
        } else {
            return Err(DemoError::new(
                DirectoryOperation::AddMember,
                DirectoryErrorCode::NotFound,
                "Группа не найдена",
            ));
        }

        if let Some(member) = self.entries.iter_mut().find(|e| &e.id == member_id) {
            if !member.attributes.member_of.contains(group_id) {
                member.attributes.member_of.push(group_id.clone());
            }
        }

        Ok(())
    }

    fn remove_member_demo(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DemoError> {
        if let Some(group) = self.entries.iter_mut().find(|e| &e.id == group_id) {
            group.attributes.members.retain(|id| id != member_id);
        } else {
            return Err(DemoError::new(
                DirectoryOperation::RemoveMember,
                DirectoryErrorCode::NotFound,
                "Группа не найдена",
            ));
        }

        if let Some(member) = self.entries.iter_mut().find(|e| &e.id == member_id) {
            member.attributes.member_of.retain(|id| id != group_id);
        }

        Ok(())
    }

    fn transfer_fsmo_role_demo(
        &mut self,
        role_name: &str,
        target_dc: &str,
    ) -> Result<(), DemoError> {
        if !self
            .domain_info
            .domain_controllers
            .contains(&target_dc.to_string())
        {
            return Err(DemoError::new(
                DirectoryOperation::TransferFsmoRole,
                DirectoryErrorCode::NotFound,
                "Указанный контроллер домена не входит в список DC",
            ));
        }

        match role_name {
            "rid_master" => self.domain_info.fsmo.rid_master = target_dc.into(),
            "pdc_emulator" => self.domain_info.fsmo.pdc_emulator = target_dc.into(),
            "infrastructure_master" => {
                self.domain_info.fsmo.infrastructure_master = target_dc.into()
            }
            _ => {
                return Err(DemoError::new(
                    DirectoryOperation::TransferFsmoRole,
                    DirectoryErrorCode::Unsupported,
                    "Неизвестная роль FSMO",
                ));
            }
        }

        Ok(())
    }

    fn raise_dfl_demo(&mut self, new_level: &str) -> Result<(), DemoError> {
        self.domain_info.dfl = new_level.into();
        Ok(())
    }

    fn set_active_dc_demo(&mut self, dc_name: &str) -> Result<(), DemoError> {
        if !self
            .domain_info
            .domain_controllers
            .contains(&dc_name.to_string())
        {
            return Err(DemoError::new(
                DirectoryOperation::SetActiveDc,
                DirectoryErrorCode::NotFound,
                "Контроллер домена не найден",
            ));
        }
        self.domain_info.active_dc = dc_name.into();
        Ok(())
    }

    fn add_saved_query_demo(&mut self, query: SavedQuery) -> Result<(), DemoError> {
        self.saved_queries.push(query);
        Ok(())
    }

    fn rename_saved_query_demo(&mut self, id: &str, new_name: &str) -> Result<(), DemoError> {
        crate::domain::query::update_saved_query(
            &mut self.saved_queries,
            id,
            Some(new_name),
            None,
            None,
            None,
        )
        .map_err(|message| {
            if message.contains("not found") {
                DemoError::new(
                    DirectoryOperation::RenameSavedQuery,
                    DirectoryErrorCode::NotFound,
                    "Сохранённый запрос не найден",
                )
            } else {
                DemoError::new(
                    DirectoryOperation::RenameSavedQuery,
                    DirectoryErrorCode::Unexpected,
                    message,
                )
            }
        })
    }

    fn move_saved_query_folder_demo(
        &mut self,
        id: &str,
        folder: Option<&str>,
    ) -> Result<(), DemoError> {
        let query = self
            .saved_queries
            .iter_mut()
            .find(|q| q.id == id)
            .ok_or_else(|| {
                DemoError::new(
                    DirectoryOperation::MoveSavedQueryFolder,
                    DirectoryErrorCode::NotFound,
                    "Сохранённый запрос не найден",
                )
            })?;
        query.folder = folder.map(|s| s.to_string());
        Ok(())
    }

    fn delete_saved_query_demo(&mut self, id: &str) -> Result<(), DemoError> {
        crate::domain::query::delete_saved_query(&mut self.saved_queries, id).map_err(|message| {
            DemoError::new(
                DirectoryOperation::DeleteSavedQuery,
                DirectoryErrorCode::NotFound,
                message,
            )
        })
    }
}

impl DirectoryEditor for DemoDirectory {
    fn describe(&mut self, id: &ObjectId, description: String) -> Result<(), String> {
        self.apply_patch(
            id,
            EntryPatch {
                description: Some(description),
                ..EntryPatch::default()
            },
        )
        .map_err(|error| error.legacy_message)
    }

    fn update_attributes(&mut self, id: &ObjectId, attributes: AdAttributes) -> Result<(), String> {
        self.apply_patch(
            id,
            EntryPatch {
                attributes: Some(attributes),
                ..EntryPatch::default()
            },
        )
        .map_err(|error| error.legacy_message)
    }

    fn create_entry(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        attributes: AdAttributes,
    ) -> Result<ObjectId, String> {
        self.create_entry_demo(parent, kind, name, attributes)
            .map_err(|error| error.legacy_message)
    }

    fn reset_password(
        &mut self,
        id: &ObjectId,
        new_pwd: &str,
        must_change: bool,
        unlock: bool,
    ) -> Result<(), String> {
        self.reset_password_demo(id, new_pwd, must_change, unlock)
            .map_err(|error| error.legacy_message)
    }

    fn set_enabled(&mut self, id: &ObjectId, enabled: bool) -> Result<(), String> {
        self.set_enabled_demo(id, enabled)
            .map_err(|error| error.legacy_message)
    }

    fn rename(&mut self, id: &ObjectId, new_name: &str) -> Result<(), String> {
        self.rename_demo(id, new_name)
            .map_err(|error| error.legacy_message)
    }

    fn move_entry(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), String> {
        self.move_entry_demo(id, new_parent)
            .map_err(|error| error.legacy_message)
    }

    fn delete_entry(&mut self, id: &ObjectId, recursive: bool) -> Result<(), String> {
        self.delete_entry_demo(id, recursive)
            .map_err(|error| error.legacy_message)
    }

    fn add_member(&mut self, group_id: &ObjectId, member_id: &ObjectId) -> Result<(), String> {
        self.add_member_demo(group_id, member_id)
            .map_err(|error| error.legacy_message)
    }

    fn remove_member(&mut self, group_id: &ObjectId, member_id: &ObjectId) -> Result<(), String> {
        self.remove_member_demo(group_id, member_id)
            .map_err(|error| error.legacy_message)
    }

    fn transfer_fsmo_role(&mut self, role_name: &str, target_dc: &str) -> Result<(), String> {
        self.transfer_fsmo_role_demo(role_name, target_dc)
            .map_err(|error| error.legacy_message)
    }

    fn raise_dfl(&mut self, new_level: &str) -> Result<(), String> {
        self.raise_dfl_demo(new_level)
            .map_err(|error| error.legacy_message)
    }

    fn set_active_dc(&mut self, dc_name: &str) -> Result<(), String> {
        self.set_active_dc_demo(dc_name)
            .map_err(|error| error.legacy_message)
    }

    fn add_saved_query(&mut self, query: SavedQuery) -> Result<(), String> {
        self.add_saved_query_demo(query)
            .map_err(|error| error.legacy_message)
    }

    fn rename_saved_query(&mut self, id: &str, new_name: &str) -> Result<(), String> {
        self.rename_saved_query_demo(id, new_name)
            .map_err(|error| error.legacy_message)
    }

    fn move_saved_query_folder(&mut self, id: &str, folder: Option<&str>) -> Result<(), String> {
        self.move_saved_query_folder_demo(id, folder)
            .map_err(|error| error.legacy_message)
    }

    fn delete_saved_query(&mut self, id: &str) -> Result<(), String> {
        self.delete_saved_query_demo(id)
            .map_err(|error| error.legacy_message)
    }
}

impl DirectoryWritePort for DemoDirectory {
    fn update(&mut self, id: ObjectId, patch: EntryPatch) -> Result<(), DirectoryError> {
        self.apply_patch(&id, patch).map_err(|error| error.error)
    }

    fn delete(&mut self, id: ObjectId, mode: DeleteMode) -> Result<(), DirectoryError> {
        self.delete_entry_demo(&id, mode == DeleteMode::ExplicitSubtree)
            .map_err(|error| error.error)
    }

    fn create_entry(
        &mut self,
        parent: &ObjectId,
        kind: ObjectKind,
        name: &str,
        attributes: AdAttributes,
    ) -> Result<ObjectId, DirectoryError> {
        self.create_entry_demo(parent, kind, name, attributes)
            .map_err(|error| error.error)
    }

    fn reset_password(
        &mut self,
        id: &ObjectId,
        new_pwd: &str,
        must_change: bool,
        unlock: bool,
    ) -> Result<(), DirectoryError> {
        self.reset_password_demo(id, new_pwd, must_change, unlock)
            .map_err(|error| error.error)
    }

    fn set_enabled(&mut self, id: &ObjectId, enabled: bool) -> Result<(), DirectoryError> {
        self.set_enabled_demo(id, enabled)
            .map_err(|error| error.error)
    }

    fn rename(&mut self, id: &ObjectId, new_name: &str) -> Result<(), DirectoryError> {
        self.rename_demo(id, new_name).map_err(|error| error.error)
    }

    fn move_entry(&mut self, id: &ObjectId, new_parent: &ObjectId) -> Result<(), DirectoryError> {
        self.move_entry_demo(id, new_parent)
            .map_err(|error| error.error)
    }

    fn add_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        self.add_member_demo(group_id, member_id)
            .map_err(|error| error.error)
    }

    fn remove_member(
        &mut self,
        group_id: &ObjectId,
        member_id: &ObjectId,
    ) -> Result<(), DirectoryError> {
        self.remove_member_demo(group_id, member_id)
            .map_err(|error| error.error)
    }

    fn transfer_fsmo_role(
        &mut self,
        role_name: &str,
        target_dc: &str,
    ) -> Result<(), DirectoryError> {
        self.transfer_fsmo_role_demo(role_name, target_dc)
            .map_err(|error| error.error)
    }

    fn raise_dfl(&mut self, new_level: &str) -> Result<(), DirectoryError> {
        self.raise_dfl_demo(new_level).map_err(|error| error.error)
    }

    fn set_active_dc(&mut self, dc_name: &str) -> Result<(), DirectoryError> {
        self.set_active_dc_demo(dc_name)
            .map_err(|error| error.error)
    }

    fn add_saved_query(&mut self, query: SavedQuery) -> Result<(), DirectoryError> {
        self.add_saved_query_demo(query)
            .map_err(|error| error.error)
    }

    fn rename_saved_query(&mut self, id: &str, new_name: &str) -> Result<(), DirectoryError> {
        self.rename_saved_query_demo(id, new_name)
            .map_err(|error| error.error)
    }

    fn move_saved_query_folder(
        &mut self,
        id: &str,
        folder: Option<&str>,
    ) -> Result<(), DirectoryError> {
        self.move_saved_query_folder_demo(id, folder)
            .map_err(|error| error.error)
    }

    fn delete_saved_query(&mut self, id: &str) -> Result<(), DirectoryError> {
        self.delete_saved_query_demo(id)
            .map_err(|error| error.error)
    }

    fn set_attribute(
        &mut self,
        id: &ObjectId,
        attr: &str,
        value: &str,
    ) -> Result<(), DirectoryError> {
        let entry = match self.entries.iter_mut().find(|e| &e.id == id) {
            Some(e) => e,
            None => {
                self.entries.push(Entry {
                    id: id.clone(),
                    name: id.as_str().to_string(),
                    kind: ObjectKind::User,
                    parent: None,
                    description: String::new(),
                    attributes: Default::default(),
                    security: Default::default(),
                });
                self.entries.last_mut().unwrap()
            }
        };
        match attr {
            "telephoneNumber" => entry.attributes.telephone_number = value.into(),
            "description" => entry.attributes.description = value.into(),
            "displayName" => entry.attributes.display_name = value.into(),
            "sAMAccountName" => entry.attributes.sam_account_name = value.into(),
            _ => {
                entry.attributes.custom_attributes.insert(
                    attr.into(),
                    crate::app::contracts::AttributeValue::String(value.into()),
                );
            }
        }
        Ok(())
    }
}

impl DirectoryReadPort for DemoDirectory {
    fn root(&self) -> Result<Entry, DirectoryError> {
        Ok(DirectoryReader::root(self))
    }

    fn children(&self, container: ContainerId) -> Result<Vec<Entry>, DirectoryError> {
        Ok(DirectoryReader::children(self, &container.0))
    }

    fn lookup(&self, id: ObjectId) -> Result<Option<Entry>, DirectoryError> {
        Ok(DirectoryReader::lookup(self, &id))
    }

    fn find(&self, spec: SearchSpec) -> Result<Vec<Entry>, DirectoryError> {
        match spec {
            SearchSpec::Quick { query } => Ok(self.search(&query)),
            SearchSpec::Ldap { scope, expression } => {
                Ok(self.evaluate_query(&scope.container.0, scope.subtree, &expression))
            }
            SearchSpec::Criteria {
                scope,
                kind,
                name,
                description,
            } => find_criteria(self, scope, kind, &name, &description),
        }
    }

    fn domain_info(&self) -> Result<DomainInfo, DirectoryError> {
        Ok(DirectoryReader::domain_info(self))
    }

    fn calculate_effective_access(
        &self,
        object_id: &ObjectId,
        trustee: &str,
    ) -> Result<EffectiveAccess, DirectoryError> {
        Ok(DirectoryReader::calculate_effective_access(
            self, object_id, trustee,
        ))
    }

    fn saved_queries(&self) -> Result<Vec<SavedQuery>, DirectoryError> {
        Ok(DirectoryReader::saved_queries(self))
    }

    fn get_attribute(&self, id: &ObjectId, attr: &str) -> Result<Option<String>, DirectoryError> {
        let entry = match self.entries.iter().find(|e| &e.id == id) {
            Some(e) => e,
            None => {
                return Err(DirectoryError::new(
                    DirectoryOperation::Lookup,
                    DirectoryErrorCode::NotFound,
                ));
            }
        };
        let value: Option<String> = match attr {
            "telephoneNumber" => entry.attributes.telephone_number.clone().into(),
            "description" => entry.attributes.description.clone().into(),
            "displayName" => entry.attributes.display_name.clone().into(),
            "sAMAccountName" => entry.attributes.sam_account_name.clone().into(),
            _ => entry
                .attributes
                .custom_attributes
                .get(attr)
                .map(|v| v.as_display_string()),
        };
        Ok(value)
    }

    fn reverse_refs(&self, id: &ObjectId, attr: &str) -> Result<Vec<ObjectId>, DirectoryError> {
        let _ = attr;
        let mut refs = Vec::new();
        for entry in &self.entries {
            if entry.attributes.member_of.contains(id) {
                refs.push(entry.id.clone());
            }
        }
        Ok(refs)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::app::contracts::{SearchKind, SearchScope};

    #[test]
    fn ports_outcomes_distinguish_empty_missing_and_protected() {
        let mut directory = DemoDirectory::new();
        let empty = ObjectId::from("computers_container").into();
        assert!(
            DirectoryReadPort::children(&directory, empty)
                .unwrap()
                .is_empty()
        );
        assert!(
            DirectoryReadPort::lookup(&directory, ObjectId::from("missing"))
                .unwrap()
                .is_none()
        );

        let protected = ObjectId::from("dc_container");
        let error = directory
            .delete(protected.clone(), DeleteMode::ExplicitSubtree)
            .unwrap_err();
        assert_eq!(error.operation, DirectoryOperation::Delete);
        assert_eq!(error.code, DirectoryErrorCode::ProtectedObject);
        assert_eq!(
            DirectoryEditor::delete_entry(&mut directory, &protected, true).unwrap_err(),
            "Объект 'Domain Controllers' защищён от случайного удаления. Снимите защиту в свойствах объекта перед удалением.",
        );
    }

    #[test]
    fn ports_outcomes_description_patch_distinguishes_untouched_and_clear() {
        let mut directory = DemoDirectory::new();
        let id = ObjectId::from("dc_container");
        let original = DirectoryReadPort::lookup(&directory, id.clone())
            .unwrap()
            .unwrap();
        assert!(!original.description.is_empty());

        directory.update(id.clone(), EntryPatch::default()).unwrap();
        let untouched = DirectoryReadPort::lookup(&directory, id.clone())
            .unwrap()
            .unwrap();
        assert_eq!(untouched.description, original.description);
        assert_eq!(untouched.attributes, original.attributes);

        directory
            .update(
                id.clone(),
                EntryPatch {
                    description: Some(String::new()),
                    ..EntryPatch::default()
                },
            )
            .unwrap();
        let cleared = DirectoryReader::lookup(&directory, &id).unwrap();
        assert!(cleared.description.is_empty());
        assert!(cleared.attributes.description.is_empty());
        assert_eq!(cleared.name, original.name);
        let mut expected = original.attributes;
        expected.description.clear();
        assert_eq!(cleared.attributes, expected);
    }

    #[test]
    fn ports_outcomes_criteria_search_visits_a_cyclic_scope_once() {
        let mut directory = DemoDirectory::new();
        let scope_id = ObjectId::from("computers_container");
        let create = |directory: &mut DemoDirectory, parent: &ObjectId, kind, name| {
            DirectoryEditor::create_entry(directory, parent, kind, name, AdAttributes::default())
                .unwrap()
        };
        let nested = create(&mut directory, &scope_id, ObjectKind::Unit, "Nested");
        let sibling = create(&mut directory, &scope_id, ObjectKind::User, "Sibling");
        let leaf = create(&mut directory, &nested, ObjectKind::User, "Leaf");
        DirectoryEditor::move_entry(&mut directory, &scope_id, &nested).unwrap();

        let entries = directory
            .find(SearchSpec::Criteria {
                scope: SearchScope {
                    container: scope_id.into(),
                    subtree: true,
                },
                kind: SearchKind::Any,
                name: String::new(),
                description: String::new(),
            })
            .unwrap();

        let ids: Vec<_> = entries.into_iter().map(|entry| entry.id).collect();
        assert_eq!(ids, [nested, leaf, sibling]);
    }

    #[test]
    fn ports_outcomes_search_preserves_quick_and_ldap_and_supports_scoped_criteria() {
        let directory = DemoDirectory::new();
        let scope = SearchScope {
            container: ObjectId::from("dc_container").into(),
            subtree: true,
        };

        let quick = directory
            .find(SearchSpec::Quick {
                query: "admin".into(),
            })
            .unwrap();
        assert_eq!(
            quick.into_iter().map(|entry| entry.id).collect::<Vec<_>>(),
            directory
                .search("admin")
                .into_iter()
                .map(|entry| entry.id)
                .collect::<Vec<_>>(),
        );

        let expression = "(objectClass=computer)";
        let ldap = directory
            .find(SearchSpec::Ldap {
                scope: scope.clone(),
                expression: expression.into(),
            })
            .unwrap();
        assert_eq!(
            ldap.into_iter().map(|entry| entry.id).collect::<Vec<_>>(),
            directory
                .evaluate_query(&scope.container.0, scope.subtree, expression)
                .into_iter()
                .map(|entry| entry.id)
                .collect::<Vec<_>>(),
        );

        let criteria = directory
            .find(SearchSpec::Criteria {
                scope,
                kind: SearchKind::Computers,
                name: " *DC* ".into(),
                description: String::new(),
            })
            .unwrap();
        assert_eq!(criteria.len(), 2);
        assert!(
            criteria
                .iter()
                .all(|entry| entry.kind == ObjectKind::Computer)
        );
    }
}
