#!/usr/bin/env nix
#!nix develop ../..#ci --command nu

# Generate a coverage report.
def main []: nothing -> nothing {
    hide-env --ignore-errors CARGO_PROFILE_DEV_CODEGEN_BACKEND RUSTDOCFLAGS

    cargo llvm-cov --no-report nextest --locked --workspace
    cargo llvm-cov --no-report --doc --locked --workspace
    cargo llvm-cov report --doctests --codecov --output-path codecov.json
}
