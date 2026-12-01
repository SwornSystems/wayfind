#!/usr/bin/env nix
#!nix develop ../..#ci --command nu

# Build the benchmarks.
def main []: nothing -> nothing {
    hide-env --ignore-errors CARGO_PROFILE_DEV_CODEGEN_BACKEND

    cargo codspeed build --locked --workspace
}
