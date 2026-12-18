#![doc = include_str!("../README.md")]

pub mod build;
pub mod routes;

// The Workers fetch handler. It exists only for wasm32 (ADR 0024), so native
// tests and clippy cover the pure modules above.
#[cfg(target_arch = "wasm32")]
mod worker;

pub use build::{build_id, stamp_page, this_build};
pub use routes::{Reply, Route, reply, route};
