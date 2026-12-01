#![expect(
    missing_docs,
    clippy::missing_panics_doc,
    clippy::unwrap_used,
    reason = "Bench"
)]

use divan::AllocProfiler;

#[path = "fixtures/gitlab_routes.rs"]
mod gitlab_routes;

#[cfg(target_arch = "aarch64")]
#[path = "suites/gitlab.rs"]
mod aarch64;

#[cfg(target_arch = "x86_64")]
#[path = "suites/gitlab.rs"]
mod x86_64;

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}
