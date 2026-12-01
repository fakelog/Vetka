//! Packaging surface for Vetka M8 (release candidate): signed Windows package,
//! signed RPM, install/update/rollback and offline packages. Each submodule
//! carries a demo-path signature marker stub (no real key), per AGENTS.md M8 DoD.

pub mod install;
pub mod offline;
pub mod rpm;
pub mod windows;
