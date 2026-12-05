# Vetka

Vetka is a desktop application for administering Active Directory. It is built with Rust and Slint and aims to replace the Windows Active Directory Users and Computers (ADUC) console for everyday directory administration.

## Try the offline demo

Install Rust 1.100 or later with Cargo, then build and launch Vetka from the repository root.

```sh
cargo build --locked
cargo run --locked
```

Vetka uses Rust edition 2024 and Slint 1.19.0 with Winit and software rendering. The `vetka` executable starts with a built-in demo directory, so you can explore the catalog and administrative workflows without a domain controller.

## Tests

```sh
cargo test --locked --workspace
cargo test --workspace --locked --features ldap
```

Live LDAP tests require an isolated lab domain controller. External pilot acceptance and real-domain-controller validation are still pending.

## Documentation

- [Product specification](docs/Vetka-ADUC-Spec.md)
- [Product roadmap](docs/Vetka-ADUC-Roadmap.md)
- [Feature matrix](docs/product/feature-matrix.md)
- [Directory UI design coverage](docs/Vetka-design-coverage.md)
