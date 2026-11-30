export const meta = {
  name: "vetka-m3-stage2",
  description:
    "M3 stage 2: LDAP filter editor (RFC4515 escape + validate, no silent clear on error), GC catalog row + search read-through, LdapDirectory real write impls (compile + fake-transport shape tests), group-membership + enable/disable + rename/move UI e2e on demo provider. Independent review + docs update. Every agent: GigaChat-4-708B-A41B.",
  whenToUse:
    "M3 milestone stage 2, run after vetka-m3-stage1 completes and its commit lands. Closes feature-matrix rows: Advanced LDAP filter editor, Global Catalog (demo-qualified rows), Real LDAP writes (compile+shape-tested), group membership/enable/rename/move e2e.",
  phases: [
    { title: "Discovery" },
    { title: "Implement" },
    { title: "Integrate" },
    { title: "Review" },
    { title: "Docs" },
  ],
};

const MODEL = "gigachat/GigaChat-4-708B-A41B";
const REPO = "/home/fakelog/Проекты/Vetka";

const CONTRACT = `
AUTHORITATIVE CONTRACT (do NOT deviate). Stage 2 assumes stage 1 landed: SavedQuery now has folder field and domain::query has parse_saved_queries_xml/write_saved_queries_xml + CRUD ports; ui/dialogs has saved-queries commands; session auth is live on the demo path; bulk engine exists in src/app/operations/bulk.rs. Stage 2 must ADD, never revert stage-1 changes.

File ownership (hard):
- A filter editor: src/app/search/mod.rs + src/domain/query.rs (+ tests inside those files). domain/query.rs already has matches_filter/split_clauses from stage 1; ADD pure fns: escape_filter_value(s) -> String (RFC 4515: backslash-hex for () * \\\\ NUL), validate_ldap_filter(s) -> Result<(),String> (rejects unbalanced parens, dangling operators, empty filter => Err with message, NEVER clears the editor text or returns silently).
- B GC catalog row + search read-through: src/app/catalog/*.rs + the session find path that SearchSpec::Ldap flows through. The catalog tree must render a Global Catalog row when DomainInfo.is_gc is true (demo default true already committed) with label "Global Catalog" and navigate to a GC scope; the search path for GC scope passes SearchSpec::Ldap and the result list must come from the existing find() impl. Tests: catalog state test that toggling domain_info.is_gc false removes the GC row; GC find returns demo entries. Do NOT touch domain/query.rs (A owns it) or ui/dialogs (D owns them).
- C LdapDirectory real write impls: src/infra/ldap/client.rs + src/infra/ldap/mod.rs ONLY (plus a cfg(test) fake transport inside client.rs). Implement create_entry/rename/move_entry/delete/set_enabled/reset_password/add_member/remove_member/transfer_fsmo_role/raise_dfl/set_active_dc against the real LDAP message path (build Add/Modify/ModRDN/Delete requests through the existing client transport, typed DirectoryError mapping: noSuchObject=>NotFound, unwillingToPerform/insufficientAccessRights=>PermissionDenied, protocol error=>Unknown). Keep demo default: without VETKA_LDAP_URL nothing in app wiring changes. Tests in client.rs: a FakeLdapTransport record/replay table (cfg(test)) asserting the request type + DN for create/rename/delete/password/member ops and that empty-dn/filter-value-escaping is rejected BEFORE any network I/O. Real isolated-lab e2e stays VETKA_LDAP_URL-gated (skip, not fail). Do NOT touch demo/mod.rs, ports.rs, session.rs, ui files.
- D group/enable/rename UI e2e: src/ui/dialogs/actions.rs (group membership card add/remove wiring, enable/disable toggle, rename/move command naming target) + src/ui/properties/group.rs + src/ui/dialogs/tests.rs e2e (demo provider: add_member + remove_member round trip on a demo group shows updated count; set_enabled disabled => entry disabled flag flips; rename => new name in list; move => parent changes). Use existing port methods (add_member/remove_member/set_enabled/rename/move_entry exist on DirectoryWritePort). Dangerous confirm for these actions must contain the target name (stage 1 added confirm naming; do not duplicate dialogs/find.rs saved-queries work). Do NOT touch domain/query.rs, search/mod.rs, catalog/, infra/ldap.
Integrate/Review/Docs agents: same roles as stage 1 (fmt + cargo test --workspace --locked --features ldap 0 failures, no NEW warnings; independent defect report; progress.md + feature-matrix.md row updates: filter editor done, GC row demo-qualified, LDAP write impl compile+shape-tested = partial-not-done until lab DC, group/enable/rename/move e2e = done demo-qualified).`;

phase("Discovery");
const discovery = await agent(
  `Read the Vetka repo at ${REPO} AFTER stage 1 finished (git log --oneline -5, git diff HEAD --stat, then src/domain/query.rs, src/app/ports.rs, src/infra/demo/mod.rs saved_queries section, src/app/session.rs auth wiring, src/ui/dialogs/find.rs + actions.rs saved-queries + confirm calls, src/app/operations/bulk.rs if present, src/app/search/mod.rs, src/app/catalog/, src/infra/ldap/client.rs write impls, src/ui/properties/group.rs, Cargo.toml). Return a concise TEXT summary (not JSON): did stage 1 land (commit + files), which of the stage-2 target files already contain stage-1 changes, and where the exact edit points are for the four stage-2 jobs (filter editor, GC row, ldap writes, group/enable/rename UI). Do not edit anything.`,
  { label: "discovery", phase: "Discovery", model: MODEL },
);

log("stage2 discovery: " + (typeof discovery === "string" ? discovery.slice(0, 500) : JSON.stringify(discovery).slice(0, 500)));

phase("Implement");
const implement = await parallel([
  () =>
    agent(
      `Vetka M3 stage 2 - YOUR FILES: src/app/search/mod.rs + src/domain/query.rs (+ tests in those files). ${CONTRACT} Step 0: git log --oneline -3 and git diff HEAD --stat; if stage 1 already changed query.rs, keep its folder/XML fns intact and ADD yours after them (do not reorder existing code). Tasks: (1) escape_filter_value: RFC4515 backslash-hex for () * \\\\ and NUL, plus a test with Cyrillic preserved verbatim and special chars escaped. (2) validate_ldap_filter: balanced parens, non-empty, no dangling &/|/! at top, returns Err(message) never Ok on bad input; test: '(objectClass=user' => Err, '(objectClass=user))' => Err, '' => Err, '(objectClass=*)' => Ok, '(&(objectClass=user)(name=O*))' => Ok. (3) wire SearchSpec::Ldap editing state in search/mod.rs: keep the raw text across validation failure (no silent clear), expose a validation error string to the UI; test: set invalid filter text -> validation error non-empty -> text preserved. Return: tests added + cargo test -p vetka --lib app::search + domain::query result lines.`,
      { label: "impl-filter-editor", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M3 stage 2 - YOUR FILES: src/app/catalog/*.rs + the session find path SearchSpec::Ldap flows through (read src/app/session.rs dispatch_search first). ${CONTRACT} Step 0: git status; preserve stage-1 changes (do not revert). Tasks: (1) catalog tree state: when domain_info().is_gc is true, a Global Catalog row exists (label 'Global Catalog', GC scope); toggling is_gc false removes it; test both directions in catalog state tests. (2) GC search read-through: entering a GC scope search passes SearchSpec::Ldap through the existing session find()/evaluate path and the result list is populated from demo entries; test: GC find returns the demo 'user' entries when filter is '(objectClass=user)'-equivalent (use existing matches_filter semantics). Do NOT touch domain/query.rs (filter-editor agent owns it), ui/dialogs (D owns them), infra/ldap (C owns it). Return: tests added + cargo test -p vetka --lib app::catalog result lines.`,
      { label: "impl-gc-row", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M3 stage 2 - YOUR FILES: src/infra/ldap/client.rs + src/infra/ldap/mod.rs ONLY (plus cfg(test) FakeLdapTransport inside client.rs). ${CONTRACT} Step 0: read the current client.rs fully (the transport, RootDSE, simple bind, TLS, existing DirectoryReadPort impls and the Unsupported write stubs). Preserve them. Tasks: implement the 10 write port methods against the real LDAP message path: build Add/Modify/ModRDN/Delete requests through the existing transport (no raw TCP in tests); map errors: noSuchObject=>NotFound, unwillingToPerform/insufficientAccessRights=>PermissionDenied, protocol error=>Unknown; empty DN or unescaped filter value MUST be rejected before any network I/O (return Err, descriptive). Add cfg(test) FakeLdapTransport (record/replay table: records request type + DN for create/rename/move/delete/password/member ops; returns success) and unit tests: create_entry builds Add with correct DN + objectClass; rename builds ModRDN; delete builds Delete; reset_password builds Modify with userPassword; add_member/remove_member build Modify member; set_enabled builds Modify userAccountControl bit; transfer_fsmo_role/raise_dfl/set_active_dc return Unsupported in stage 2 with a descriptive message (they need a real DC, M6 scope) and document that. The isolated-lab test in mod.rs stays VETKA_LDAP_URL-gated (skip without DC). cargo test -p vetka --features ldap --lib infra::ldap result lines. Do NOT touch demo/mod.rs, ports.rs, session.rs, ui files.`,
      { label: "impl-ldap-writes", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M3 stage 2 - YOUR FILES: src/ui/dialogs/actions.rs + src/ui/properties/group.rs + src/ui/dialogs/tests.rs ONLY. ${CONTRACT} Step 0: git diff HEAD --stat; preserve stage-1 saved-queries + dangerous-confirm naming changes (ADD, never revert). Tasks: (1) group membership card: add_member/remove_member buttons wired through existing DirectoryWritePort methods (pattern: add_saved_query at actions.rs:153); e2e test on demo provider: add member -> group member count +1, remove -> back. (2) enable/disable toggle: set_enabled wired to a checkbox/toggle; e2e: toggle off -> entry disabled flag flips, toggle on -> back. (3) rename/move: rename + move_entry wired with a confirm naming the target object; e2e: rename -> new name in list, move -> parent id changes. (4) every confirm message (remember stage 1 already named targets for FSMO/password/bulk-delete) must contain the target name; add a test asserting the message string contains the object name. Run the dialog test suite, paste result lines. Do NOT touch domain/query.rs, search/mod.rs, catalog/, infra/ldap, app/operations/bulk.rs.`,
      { label: "impl-group-enable-rename-ui", phase: "Implement", model: MODEL },
    ]),
);

phase("Integrate");
const integrate = await agent(
  `Vetka M3 stage 2 - integrate. ${CONTRACT}
The 4 implementers (impl-filter-editor, impl-gc-row, impl-ldap-writes, impl-group-enable-rename-ui) finished in parallel. Steps: (1) git status: resolve any conflict markers by keeping the union of intended edits (stage-1 changes are sacred - never revert them; when two agents touched the same file outside ownership, prefer the stage-1 side for query.rs/dialogs and the stage-2 side for its own files, then make it compile). (2) cargo fmt --all. (3) cargo test --workspace --locked --features ldap 2>&1 | tail -40 and grep test result:/error[/FAILED/warning: - fix every NEW warning this stage introduced and every compile error; pre-existing unrelated warnings (Slint binding loop etc.) are not your concern. (4) If green and no new warnings: git add -A && git commit -m "m3: stage2 filter editor (RFC4515 escape + validate-no-silent-clear), GC catalog row + search read-through, LdapDirectory real write impls (fake-transport shape tests), group/enable/rename/move UI e2e; N tests green". (5) Return a concise text summary: conflicts count, final test summary line, new warnings left (none expected), committed yes/no.`,
  { label: "integrate", phase: "Integrate", model: MODEL },
);

phase("Review");
const review = await agent(
  `Vetka M3 stage 2 - INDEPENDENT REVIEW (not the implementer). Read git show HEAD --stat + the diff of the stage-2 commit, plus the changed files. Verify against CONTRACT: escape_filter_value RFC4515 (test covers () * \\\\ NUL + Cyrillic preserved), validate_ldap_filter returns Err on unbalanced/empty and NEVER clears text (test), GC row appears when is_gc true and disappears when false (test), GC search read-through returns demo entries (test), LdapDirectory write impls build real request shapes via FakeLdapTransport + empty-DN rejected pre-network + 3 DC/forest ops return Unsupported with message, group/enable/rename/move e2e pass on demo provider + confirm messages contain target name, no stage-1 changes reverted (git diff HEAD~1 must still contain the stage-1 commit). Report defects as { location, evidence, criticality, consequence, recommended_fix } or honestly "no defects" — do not invent.`,
  { label: "review", phase: "Review", model: MODEL },
);

phase("Docs");
const docs = await agent(
  `Vetka M3 stage 2 - update docs ONLY: docs/development/progress.md M3 section (filter editor done; GC row demo-qualified; LDAP write impls compile + shape-tested but lab-DC e2e pending => partial; group/enable/rename/move e2e demo-qualified), docs/product/feature-matrix.md rows: "Advanced LDAP filter editor" -> done, "Global Catalog" -> done (demo-qualified; real GC read-through still lab-gated, note honestly), "Real LDAP/AD provider" stays missing/partial (writes now shape-tested, no lab DC), "Authentication" stays missing (real Kerberos lab-gated; demo login is partial), "Group membership add/remove" -> done, "Enable/disable account" -> done, "Rename / move object" -> done. Also roadmap.md M2/M3 status lines. Do not edit source. Return a concise text summary of what you changed.`,
  { label: "docs", phase: "Docs", model: MODEL },
);

function asText(v) {
  return typeof v === "string" ? v.slice(0, 500) : (v == null ? "null" : JSON.stringify(v).slice(0, 500));
}

return {
  phase: "done",
  discovery: asText(discovery),
  implement: (implement || []).map((r) => (r == null ? "FAILED" : typeof r === "string" ? "ok" : "ok")),
  integrate: asText(integrate),
  review: asText(review),
  docs: asText(docs),
};
