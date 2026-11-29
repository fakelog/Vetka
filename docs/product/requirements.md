# Vetka product requirements

Product: **full ADUC replacement** — a cross-platform (Rust/Slint) console for
Active Directory / LDAP administration. Authoritative spec: `docs/Vetka-ADUC-Spec.md`.
This file states the **complete mandatory capability set**, not a demo subset.

## Problem
ADUC (`dsa.msc`) is Windows-only MMC. Vetka gives operators a cross-platform
console that performs the **same** directory administration — real LDAP/AD,
auth, TLS, multi-domain, GC, saved queries, ACL/delegation, FSMO, bulk ops —
not a read-only demo.

## Target user
Domain admin, delegated operator (help desk), workstation operator, auditor —
the same roles ADUC serves, with the same per-role rights boundaries.

## Mandatory capabilities (all in roadmap; none may be dropped for scope)
1. **Connect to Active Directory / LDAP** — real provider behind the existing
   `DirectoryReadPort`/`DirectoryWritePort` traits. RootDSE, naming contexts,
   schema, controls, writable DC vs RODC vs GC detection.
2. **Real data providers** — LDAP provider (primary); demo provider stays as the
   offline test double. Provider is swappable per session.
3. **Authentication & session management** — Windows SSO (Kerberos), Linux
   Kerberos ticket, explicit UPN / `DOMAIN\user`, session profile without
   stored password, ticket refresh/expiry, logout clears state.
4. **Protected connections** — LDAPS/StartTLS, signing/sealing, channel binding
   where required; invalid cert / untrusted CA / no-negotiation = hard refusal,
   no silent downgrade.
5. **Domain & DC discovery** — auto-discovery (site-aware), manual DNS-domain /
   FQDN DC entry, DC list and switch, domain switch resets stale refs/rights.
6. **Multi-domain forest** — navigate child domains, trust boundaries, referrals
   restricted to allowed targets; GC search across forest + DC read-through for
   full object.
7. **Global Catalog** — forest-wide search over the GC partial-attribute set;
   full card / write goes to the owning DC.
8. **Object management** — users, computers, groups, OU: create (wizard), copy
   template, rename, move (incl. cross-domain in-forest), delete (with
   accidental-deletion protection), properties Apply/OK/Cancel, multi-select
   mixed-class property pages ("different values").
9. **Attribute editor** — schema-driven: string/number/large-integer/bool/DN/
   reference/UTC-time/FILETIME/GUID/SID/bytes/enum/multi-valued; "only set",
   "required/optional", "read-only" filters; direct `member`/`memberOf`/reverse
   refs handled per AD semantics.
10. **Group membership** — add/remove single values, primary group, nested
    membership, foreignSecurityPrincipal, unresolved SID, range retrieval for
    5 001+ member groups.
11. **Passwords & lockouts** — admin reset, must-change-next-logon, unlock
    (separate or combined), password policy incl. resultant per-user policy;
    two different delegations give two different results.
12. **ACL, delegation, effective permissions** — owner/DACL/SACL as independent
    parts of `nTSecurityDescriptor`; inheritance enable/disable/convert/propagate;
    object/attribute ACEs, property sets, validated writes, control access
    rights; Effective Access computed with equivalent semantics and shown
    limitations; Delegation of Control wizard (built-in + custom tasks);
    protected principals / AdminSDHolder / SDProp — no hidden bypass.
13. **Advanced LDAP queries** — simple + criteria + custom LDAP filter editor;
    presence/equality/prefix/AND/OR/NOT/matching-rules; escaped values
    (Cyrillic, parens, star, backslash); filter error does not silently clear
    prior results.
14. **Saved queries** — virtual node, folders, create/edit/move/rename/delete,
    re-run; ADUC XML import **and** export (round-trip verified); unsupported
    field reported before overwrite.
15. **Bulk operations** — multi-select description save, enable/disable, reset
    password, add/remove group members, delete (with protection); per-GUID
    report: changed / skipped / denied / unknown.
16. **FSMO** — view three domain role owners; transfer RID Master / PDC
    Emulator / Infrastructure Master to a target writable DC; confirm; failure
    does not silently become seizure. (Forest roles are a later explicit
    milestone, not dropped.)
17. **ADUC admin scenarios** — the operator console scenarios from the spec
    (find user, unlock, reset password in own OU and correct refusal outside;
    computer join/reset; group membership; delegation; GPO/RSoP transitions;
    RODC PRP; LAPS/BitLocker where the profile includes EXT-03/04).
18. **Error & partial-failure handling** — distinguish "no data" from "access
    denied" from "partial result"; unknown-outcome write is not auto-retried;
    cancellation vs timeout vs disconnect; no swallowed errors.
19. **Security of admin operations** — dangerous actions require explicit
    confirmation naming the target; no secrets in logs/export/diagnostics;
    least-privilege session; no TLS bypass.
20. **Professional UX/UI** — full design system in FigCraft, keyboard nav, focus,
    contrast, localization RU/EN, empty/loading/error/disabled/partial states,
    no decorative effects without functional justification.
21. **Build, packaging, ops docs** — signed Windows package, RPM for Fedora,
    install/update/rollback, profile matrix, release protocol, no-secrets
    diagnostics, ops handbook.

## Explicitly NOT in scope (separate products, not "later")
- GPO editor, DNS, sites & replication as a separate product.
- Forest trusts, Entra ID, MECM console.
- AD Recycle Bin and fine-grained password policies (ADAC) — possible later
  extensions, tracked but not committed.

## Acceptance (whole product, not a single release)
- `cargo build --locked --bin vetka` green.
- `cargo test --workspace` 0 failures (incl. real LDAP/AD integration tests in
  an isolated lab when a DC is available; otherwise the demo provider + e2e UI
  tests are the verifiable proxy, and the lab gap is recorded as a blocker).
- App launches and a real LDAP/AD session connects (or a recorded blocker
  explains why not in this environment).
- Every applicable REF-02 row is "проверено" for the claimed profile — not
  "percent of screens".
- No data loss, no secret disclosure, no false-successful write, no blocking
  divergence vs the reference build.

## Non-functional
- Async I/O off the GUI thread (existing contract).
- Accessible Slint UI (theme, keyboard nav) as the platform allows.
- p95 measured, not assumed.
