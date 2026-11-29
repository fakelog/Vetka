# Vetka architecture (overview)

Full source layout in repository root `src/`. This is a durable pointer doc.

## Workspace
- `vetka` (main crate, src/) + `crates/error_handler` (shared error type).
- Rust edition 2024, Slint 1.19.0 (winit + software renderer), single async I/O
  background thread per contract.

## Layer map
- `src/app/` — application shell & UI orchestration
  - `catalog/` — directory catalog tree data + model
  - `properties/` — property inspector (tabs + `IPropertySource` routing)
  - `search/` — search session, scanner, matcher, merger, dispatch
  - `operations/`, `wizards/` — operations and create-wizards (wizards stub in R1)
  - `session/` — `App::dispatch_search`, `dispatch_window`, console scenario engine
  - `contracts/`, `ports/`, `routing/` — ports & adapters seams
- `src/domain/` — domain models
- `src/infra/demo/` — in-memory demo provider (catalog, objects, properties)
- `src/ui/` — Slint `.slint` components + Rust bindings
- `tests/` — lib + integration tests (ui/, catalog/, properties/, search/, session/)

## Data flow (read)
Demo provider -> catalog tree / object list / property source -> session dispatch ->
Slint UI. Search feeds the same list+inspector.

## Key invariants
- Search borrow discipline: don't hold `&mut search` across `self.next_request_id()`
  / `self.dispatch_window()` (fix lives in `session.rs`).
- Toolbar navigation driven by programmatic `invoke_*` callbacks in tests.

## Decisions log
See `docs/decisions/` (to be added as ADRs are made). First decisions recorded:
1. Release 1 = demo-interface read/organise milestone (not ADUC parity).
2. Keep writes/LDAP/auth out of R1.
