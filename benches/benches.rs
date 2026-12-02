#![expect(
    missing_docs,
    clippy::let_underscore_must_use,
    clippy::missing_panics_doc,
    clippy::unwrap_used,
    reason = "Bench"
)]

use divan::AllocProfiler;

mod fixtures {
    pub(crate) mod gitlab_routes;
    pub(crate) mod matchit_routes;
    pub(crate) mod path_tree_routes;
}

#[cfg(target_arch = "aarch64")]
#[path = "suites"]
mod aarch64 {
    mod gitlab;
    mod matchit;
    mod path_tree;
    mod stress;
}

#[cfg(target_arch = "x86_64")]
#[path = "suites"]
mod x86_64 {
    mod gitlab;
    mod matchit;
    mod path_tree;
    mod stress;
}

#[global_allocator]
static ALLOC: AllocProfiler = AllocProfiler::system();

fn main() {
    divan::main();
}
