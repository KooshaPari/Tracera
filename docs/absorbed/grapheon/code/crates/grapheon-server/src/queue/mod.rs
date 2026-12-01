//! Grapheon spec 008 P1+P2: phenodag fleet-queue absorption.
//!
//! Ports the full phenodag v0.3.0 (Go) surface into Grapheon's Rust core.
//! See docs/specs/008-phenodag-absorption.md.

pub mod claim;
pub mod dedup;
pub mod export;
pub mod heartbeat;
pub mod init;
pub mod lifecycle;
pub mod beads_compat;
pub mod scanner;
pub mod sqlite_init;
pub mod status;

