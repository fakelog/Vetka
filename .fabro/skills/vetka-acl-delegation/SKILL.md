---
name: vetka-acl-delegation
description: Use when editing ACL/ACE/security-descriptor/Effective Access/AdminSDHolder/SDProp/delegation-wizard code: src/domain/{security,effective_access,adminsd,delegation}.rs, src/ui/properties/security_tab.slint + effective_access.rs, src/app/operations/{access,protect,delegation}.rs. Triggers on ACL, ACE, DACL, SACL, effective access, delegation, AdminSDHolder, SDProp, owner.
---

# Vetka ACL & Delegation

M5 domain model for security descriptors and the delegation wizard. B-owned
(effective access, AdminSDHolder) and C-owned (delegation) — the same layer
rules as `vetka-rust-engineering` apply.

## Data model (`src/domain/security.rs`)

- `Ace { trustee, access_mask: u32, ace_type: Allow|Deny, inherited: bool,
  applies_to }`.
- `SecurityDescriptor { owner, dacl: Vec<Ace>, sacl: Vec<Ace> }`. Default DACL
  grants Full Control (`0x000F01FF`) to Administrator / Domain Admins /
  Enterprise Admins / SYSTEM / Authenticated Users on "This object and all
  descendant objects".
- Owner defaults to `"Domain Admins"`.

## Effective Access (`src/domain/effective_access.rs`)

Equivalent semantics to the ADUC "Effective Access" tab — explicitly
**equivalent, not a reimplementation of real token-groups expansion**:

- The object's **owner effectively holds Full Control**.
- An **explicit deny ACE wins** over any allows.
- **Inherited allow ACEs are additive**.
- Anything needing a real DC is surfaced as an **explicit limitation string**
  (never silently guessed): group-membership/token-groups expansion beyond
  built-in principals, SDProp/AdminSDHolder evaluation, object vs attribute
  ACEs, property sets, validated writes, control access rights.
- Built-in full-control principals: Administrator, Domain Admins, Enterprise
  Admins, SYSTEM. Helpdesk principals: `helpdesk`, `dserov`.
- `calculate_effective_access(object_id, trustee)` reads only the object's
  `owner`+`dacl` fields; `effective_access_report` is the port default that
  delegates to it.

## AdminSDHolder / SDProp (`src/domain/adminsd.rs`)

- `PROTECTED_PRINCIPALS = ["Administrator","Domain Admins","Enterprise Admins"]`
  (case-insensitive `is_protected`).
- `refuse_protected_dacl(sd, principal)` returns `Err(SdPropRefusal)` for
  protected principals, `Ok(())` otherwise. **The UI refuses the edit and
  surfaces the refusal — never a silent AdminSDHolder edit.** The refusal must
  reach the user, not be swallowed.

## Delegation wizard (`src/domain/delegation.rs`)

`DelegationTask { name, trustee, access_mask, applies_to }` templates:

- `reset_password` — `Reset Password` + `Unlock account`, mask
  `0x00000020 | 0x00000001`, "Descendant user objects".
- `read_only` — mask `0x00020094`, "Descendant objects".
- `take_ownership` — write owner, mask `0x00020000`.

Built-in templates + custom-task path live in `src/app/operations/delegation.rs`
and render via `ui/dialogs/delegation_wizard.slint` +
`src/ui/properties/security.rs`.

## Where the wires go

- Read/apply: `src/app/operations/access.rs` (Effective Access),
  `protect.rs` (AdminSDHolder refusal), `delegation.rs` (wizard apply).
- UI: `src/ui/properties/security.rs` + `security_tab.slint` (owner/ACE
  editor: inheritance enable/disable/convert/propagate, object/attribute ACEs,
  property sets, validated writes, control access rights),
  `effective_access.rs` + `effective_access` row in the catalog.
- `domain/security.rs` `apply_*`/`is_protected`/`PROTECTED_PRINCIPALS` are
  currently dead symbols (M5 warning-fix cycle must wire them into live
  demo/prod paths, not `#[allow]`).

## Verification

- `cargo test --workspace --locked --features ldap` → 0 failures; the demo
  effective-access + refusal paths have unit coverage.
- `PROTECTED_PRINCIPALS` write-refusal is asserted to surface (not drop) the
  `SdPropRefusal`.
- Owner full-control + deny-wins + inherited-additive each have a positive
  and negative test case in the demo directory.
- No new cross-layer `ui/*` → `domain` import (route through `app`).
