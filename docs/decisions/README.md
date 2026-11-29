# Vetka decisions (ADRs)

Lightweight architecture decision records. One file per decision, numbered.

## ADR 001 — First release is the demo-interface milestone
- Date: 2026-11-29
- Status: accepted
- Context: ADUC parity is multi-year; roadmap defines the first checkable result as
  "interface on demo data / operator passes console scenarios on in-memory demo
  catalog before M1".
- Decision: Release 1 scope = read/organise console scenarios on the in-memory
  demo catalog, through the real UI. No LDAP, auth, object writes.
- Consequences: immediately shippable/checkable; writes deferred to later milestones.

## ADR 002 — Tests use programmatic navigation callbacks, not coordinate clicks
- Date: 2026-11-29
- Status: accepted
- Context: coordinate toolbar clicks (x=1180/356) didn't match real toolbar geometry
  and flaked.
- Decision: navigation tests call the same `invoke_back/forward/up/end_session`
  DirectoryUi callbacks the toolbar buttons trigger; coordinate clicks kept only
  for the tree toggle.
- Consequences: stable, geometry-independent navigation tests.
