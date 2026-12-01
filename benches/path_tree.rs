#![expect(
    missing_docs,
    clippy::let_underscore_must_use,
    clippy::missing_panics_doc,
    clippy::unwrap_used,
    reason = "Bench"
)]

use divan::AllocProfiler;

#[path = "fixtures/path_tree_routes.rs"]
pub mod routes;

#[cfg(target_arch = "aarch64")]
#[path = "suites/path_tree.rs"]
mod aarch64;

#[cfg(target_arch = "x86_64")]
#[path = "suites/path_tree.rs"]
mod x86_64;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}
