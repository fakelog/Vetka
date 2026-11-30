export const meta = {
  name: "vetka-m3-stage1",
  description:
    "M3 stage 1: make the committed auth-session skeleton live (demo path), saved-queries CRUD + ADUC XML import/export round-trip (domain+port+demo+UI), dangerous-action confirm naming the target, bulk-ops engine (describe/enable/password/member + per-GUID report). Independent review + docs update. Every implementer: GigaChat-4-708B-A41B.",
  whenToUse:
    "M3 milestone: auth session lived + saved-queries XML + bulk engine + dangerous-confirm on the demo provider; closes feature-matrix rows that are demo-qualifiable.",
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
AUTHORITATIVE CONTRACT (do NOT deviate):
- SavedQuery gains one field: pub folder: Option<String> (None = root folder). ADUC XML:
  <SavedQueries><Query name desc><Filter>...</Filter><RootContainer>...</RootContainer><IncludeSubcontainers>true|false</IncludeSubcontainers></Query><Folder name=...>...nested...</Folder></SavedQueries>.
- domain::query adds pure fns: parse_saved_queries_xml(&str) -> Result<Vec<SavedQuery>,String>, write_saved_queries_xml(&[SavedQuery]) -> String (UTF-8, Cyrillic-safe), crud fns update_saved_query(queries: &mut Vec<SavedQuery>, id, name/desc/filter/folder moves) and delete_saved_query.
- ports::DirectoryWritePort adds: rename_saved_query(&mut self, id: &str, new_name: &str) -> Result<(),DirectoryError>; move_saved_query_folder(&mut self, id: &str, folder: Option<&str>) -> Result<(),DirectoryError>; delete_saved_query(&mut self, id: &str) -> Result<(),DirectoryError>. Rc blanket mirrors them.
- DemoDirectory impls: rename/move-folder/delete against self.saved_queries (id-match, NotFound if absent). LdapDirectory (client.rs): all three return Unsupported (real impl = later stage).
- UI (dialogs/find.rs + dialogs/actions.rs): saved-queries list shows folders; Rename/Move-to-folder/Delete commands; Import XML file + Export XML file commands routed through the pure domain fns (invalid XML => error shown, list NOT cleared); dangerous confirm message for FSMO transfer / password reset / bulk delete MUST contain the target object's name.
- Bulk engine: NEW file src/app/operations/bulk.rs (pub mod bulk in operations/mod.rs). enum BulkOp { Describe(String), SetEnabled(bool), ResetPassword{new_pwd:String,must_change:bool,unlock:bool}, AddMember(ObjectId), RemoveMember(ObjectId) } + struct PerGuidReport { guid, outcome: Changed|Skipped|Denied|Unknown, detail } + fn run_bulk(dir: &mut dyn DirectoryWritePort, targets: &[ObjectId], op: &BulkOp) -> Vec<PerGuidReport> mapping PermissionDenied=>Denied, NotFound/NoData=>Skipped, other Err=>Unknown, Ok=>Changed. Demo-qualifying tests in the same file.
- Auth live: demo login constructs AuthKind::Sso (display_name "Vetka demo (SSO)"), logout() clears; session field auth is read by an is_authenticated guard on write ops + a test proves login->logout round trip; begin_bind/end_bind exercised so the "never constructed/never read" warnings for Sso/Upn/DomainUser/auth disappear.
Milestone exit rule: cargo test --workspace --locked --features ldap 0 failures; cargo fmt on changed files; no NEW compiler warnings vs baseline (the auth/saved-query "never used" warnings must be REMOVED by this stage).`;

phase("Discovery");
const discovery = await agent(
  `Read the Vetka repo at ${REPO} (start: src/domain/query.rs, src/app/ports.rs, src/infra/demo/mod.rs lines 980-1240 and 640-660, src/infra/ldap/client.rs lines 20-60 and 230-290, src/ui/dialogs/find.rs, src/ui/dialogs/actions.rs, src/app/session.rs lines 1380-1500, src/bootstrap.rs, src/app/operations/mod.rs + bulk_delete.rs, Cargo.toml). Return a concise TEXT summary (NOT JSON): which files exist with the relevant line ranges, the exact current SavedQuery struct fields, the exact port method names, where the demo Session is constructed, and any gaps. Do not edit anything.`,
  { label: "discovery", phase: "Discovery", model: MODEL },
);

log("discovery: " + (typeof discovery === "string" ? discovery.slice(0, 600) : JSON.stringify(discovery).slice(0, 600)));

phase("Implement");
const implement = await parallel([
  () =>
    agent(
      `Vetka M3 stage 1 — YOUR FILE: src/domain/query.rs (+ src/domain/mod.rs re-exports ONLY if needed). ${CONTRACT}
Tasks: (1) add pub folder: Option<String> to SavedQuery (default None via a new constructor or struct literal update at every existing construction site in src/infra/demo/mod.rs lines 40-60 and src/app/session.rs — but you may only EDIT domain/query.rs and domain/mod.rs; the demo construction sites belong to the "ports+demo" agent, coordinate by CONTRACT shape, do not touch their files). (2) Implement parse_saved_queries_xml (tolerant: ignores unknown elements, trims text, accepts true/false for IncludeSubcontainers, keeps nested Folder paths as "parent/child"), write_saved_queries_xml (exact round-trip: parse(write(x)) == x for folder nesting + Cyrillic names), pure CRUD helpers update_saved_query/delete_saved_query on Vec<SavedQuery> (id match; delete of missing id is Ok(noop)). (3) Tests in query.rs: round-trip of a 3-level folder tree with Cyrillic UTF-8; invalid XML (broken tag, unescaped &) returns Err without clearing; empty <SavedQueries/> gives empty list; filter text preserved verbatim including (objectClass=*). Return: list of tests added + their results (run cargo test -p vetka --lib domain::query and paste the test result lines).`,
      { label: "impl-domain-savedqueries", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M3 stage 1 — YOUR FILES: src/app/ports.rs, src/infra/demo/mod.rs, src/infra/ldap/client.rs ONLY. ${CONTRACT}
Tasks: (1) add rename_saved_query / move_saved_query_folder / delete_saved_query to DirectoryWritePort + the Rc<P> blanket impl (same signature as add_saved_query pattern at ports.rs lines 59, 175-177). (2) DemoDirectory: impl the three against self.saved_queries (id match; delete missing id => Ok(noop); move to folder None = root; also update the demo seed queries in lines 40-60 to the new SavedQuery shape with folder: None). (3) LdapDirectory client.rs: add the three impls returning DirectoryError::new(..., DirectoryErrorCode::Unsupported) exactly like add_saved_query at line 277-278. (4) Tests in demo mod.rs tests section: add_saved_query then rename then move_folder then delete round trip; delete-missing-is-noop; move-to-root. Run cargo test -p vetka --lib infra::demo and paste result lines. Do NOT edit domain/query.rs or ui files.`,
      { label: "impl-ports-demo", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M3 stage 1 — YOUR FILES: src/ui/dialogs/find.rs, src/ui/dialogs/actions.rs, src/ui/dialogs/tests.rs ONLY. ${CONTRACT}
Tasks: (1) saved-queries list: render folder path (or "root"), Rename / Move-to-folder / Delete commands wired through session directory write ports (add_saved_query already exists at actions.rs:153 — mirror that pattern for the three new ports). (2) Import XML + Export XML commands: import uses domain::query::parse_saved_queries_xml (on Err show the error via existing error path, do NOT clear existing list); export uses write_saved_queries_xml and writes UTF-8 bytes. (3) dangerous confirm: wherever FSMO transfer / password reset / bulk delete are confirmed, make the message string contain the target object's name (existing confirm calls — find them and add the name). (4) e2e test in dialogs/tests.rs: import XML with 2 queries in a folder => list shows both + folder => rename one => export => parse the exported bytes => round-trip equal. Run the dialog test suite, paste result lines. Do NOT edit domain/query.rs, ports.rs, demo/mod.rs, session.rs, operations/ files.`,
      { label: "impl-ui-savedqueries-confirm", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M3 stage 1 — YOUR FILES: src/app/session.rs, src/bootstrap.rs ONLY (plus a new #[cfg(test)] mod in session.rs). ${CONTRACT}
Tasks: make the committed AuthSession/AuthKind live in the demo path: (1) find where the demo Session is constructed (bootstrap.rs / session.rs new()) and call a new method Session::login_sso_for_demo() that sets self.auth.kind = Some(AuthKind::Sso), display_name = "Vetka demo (SSO)", binding=false. (2) Add a write-op guard: before the existing write methods run, check self.auth.is_authenticated() — demo session is always authenticated (Sso), so no behavior change for demo; keep real-provider path future-proof (the guard reads self.auth — this kills the "field auth is never read" warning). (3) Add Session::logout_demo() that calls self.auth.logout() (clears kind/display_name/binding) and a test login->is_authenticated true->logout->kind None + display_name empty. (4) Exercise begin_bind/end_bind in the test so Sso/Upn/DomainUser construction sites + auth reads exist. (5) Do NOT implement real Kerberos/UPN bind (lab-gated M1 row, later stage). Run cargo test -p vetka --lib app::session and paste result lines. Target: the warnings "variants Sso/Upn/DomainUser never constructed", "field auth is never read", "methods auth/auth_mut never used" must be GONE after your change.`,
      { label: "impl-auth-live", phase: "Implement", model: MODEL },
    ),
  () =>
    agent(
      `Vetka M3 stage 1 — YOUR FILES: src/app/operations/bulk.rs (NEW) + src/app/operations/mod.rs (add pub mod bulk) ONLY. ${CONTRACT}
Tasks: implement the bulk engine: BulkOp enum, PerGuidReport struct (outcome enum Changed/Skipped/Denied/Unknown + detail String), run_bulk(dir: &mut dyn DirectoryWritePort, targets: &[ObjectId], op: &BulkOp) -> Vec<PerGuidReport> mapping DirectoryError code PermissionDenied=>Denied, NotFound/NoData=>Skipped, other Err=>Unknown, Ok=>Changed. Compose ONLY existing port methods (update/reset_password/set_enabled/add_member/remove_member already exist on DemoDirectory — do NOT touch demo/mod.rs). Tests in the same file (cfg(test) mod): describe on 3 demo users (2 changed, 1 missing=>skipped), set_enabled disabled, reset_password with must_change+unlock, add_member/denied path (construct a DirectoryError with PermissionDenied and a fake dir impl — simplest: a minimal in-file test double implementing DirectoryWritePort that returns PermissionDenied for one guid, Ok for others; avoid touching demo/mod.rs). Run cargo test -p vetka --lib app::operations::bulk and paste result lines.`,
      { label: "impl-bulk-engine", phase: "Implement", model: MODEL },
    ]),
);

phase("Integrate");
const integrate = await agent(
  `Vetka M3 stage 1 — integrate. ${CONTRACT}
The 5 implementer agents (labels impl-domain-savedqueries, impl-ports-demo, impl-ui-savedqueries-confirm, impl-auth-live, impl-bulk-engine) have finished in parallel and may have left merge conflicts ONLY if they stepped outside file ownership (map: domain/query.rs+domain/mod.rs=domain; ports.rs+demo/mod.rs+ldap/client.rs=ports-demo; ui/dialogs/*=ui; session.rs+bootstrap.rs=auth; operations/bulk.rs+operations/mod.rs=bulk). Steps: (1) git status — if any file has conflict markers, resolve them by keeping the implementer's intended edit (re-read the file, remove <<<<<<< blocks, apply the union of both sides' intended changes; if genuinely ambiguous, prefer the domain contract shape). (2) cargo fmt --all (format only; do not reformat unrelated files beyond the changed ones). (3) cargo test --workspace --locked --features ldap 2>&1 | tail -30 and grep -E "test result:|error[|FAILED|warning:" — fix every NEW warning this stage introduced (baseline lib had warnings incl. Sso/Upn/DomainUser never constructed, field auth never read, add_saved_query never used — those MUST be gone now; pre-existing unrelated warnings like the Slint binding loop are not your concern). Fix compile errors by reading the actual files. (4) If tests are green and no new warnings, commit: git add -A && git commit -m "m3: stage1 saved-queries CRUD+XML round-trip, auth live (demo), dangerous-confirm names target, bulk engine; N tests green" (N = real count). (5) Return a concise text summary: conflicts count, final test summary line, any new warnings left, committed yes/no.`,
  { label: "integrate", phase: "Integrate", model: MODEL },
);

phase("Review");
const review = await agent(
  `Vetka M3 stage 1 — INDEPENDENT REVIEW (you did NOT implement; you are not the implementer). Read the git diff of the last commit (git show HEAD --stat + git diff HEAD~1) and the changed files. Verify against the CONTRACT above (saved-queries folder field + parse/write XML round-trip + CRUD ports + demo impls + ldap Unsupported stubs + UI rename/move/delete/import/export + dangerous confirm contains target name + bulk engine mapping + auth live demo login/logout + per-GUID report). For each defect: { location (file:line), evidence (paste the line), criticality (critical/major/minor), consequence, recommended fix }. Check: no silent list clear on XML parse error (must return Err), delete-missing-is-noop vs port error semantics match, round-trip test covers Cyrillic + nested folder, per-GUID report covers all four outcomes, auth guard actually reads self.auth, warnings removed. If no defects, say "no defects" honestly — do not invent issues. Return a concise text summary with the defect count and any defect lines.`,
  { label: "review", phase: "Review", model: MODEL },
);

phase("Docs");
const docs = await agent(
  `Vetka M3 stage 1 — update docs ONLY: docs/development/progress.md (M3 section: mark which rows are now live — auth session demo path lived, saved-queries CRUD+XML round-trip demo-qualified, bulk engine demo-qualified, dangerous confirm names target; keep network/auth/ACL rows partial/missing honestly), docs/product/feature-matrix.md rows: "Saved queries CRUD + ADUC XML import/export" -> done (demo-qualified, test-covered), "Advanced LDAP filter editor" -> stays missing (not this stage), "Multi-select bulk ops + per-GUID report" -> done (demo), "Dangerous-action confirmation naming target" -> done, "Authentication (SSO/Kerberos/UPN)" -> stays missing (real Kerberos lab-gated; demo login round-trip recorded as partial in progress.md only). Also docs/development/roadmap.md M2/M3 line statuses if the milestone exit wording changed. Do not edit source. Return a concise text summary of what you changed.`,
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
