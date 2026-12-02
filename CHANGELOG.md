# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [1.2.1](https://github.com/SwornSystems/wayfind/compare/v1.2.0...v1.2.1) - 2026-12-02

### Documentation
- Update benchmark results ([cfa603e](https://github.com/SwornSystems/wayfind/commit/cfa603e35dd8ca7fb809e85c2e67a05a1a12a9ee))

## [1.2.0](https://github.com/SwornSystems/wayfind/compare/v1.1.2...v1.2.0) - 2026-12-02

### Features
- Tweak public API ([ec05896](https://github.com/SwornSystems/wayfind/commit/ec05896af5dac71461db75b58ae4bc1e0a61a9c5))
- Raise MSRV to 1.88 ([7a21bbf](https://github.com/SwornSystems/wayfind/commit/7a21bbf2e0c65d3e65dd0f00ff7676ca1b9549cf))
- Switch to lazy matching parameters ([818af9c](https://github.com/SwornSystems/wayfind/commit/818af9c24495799eaa08c1c4a7d9df341a01c9ef))
- Allow duplicate parameter names ([1f46236](https://github.com/SwornSystems/wayfind/commit/1f46236102f679faae939a2fc993454f6184ed53))

### Fixes
- Bring back named parameters ([7e6fb41](https://github.com/SwornSystems/wayfind/commit/7e6fb41ffb0fcdd8f69331b7dc14462271738da2))
- Merge common node types ([031d29f](https://github.com/SwornSystems/wayfind/commit/031d29f49726363d03e85960ad0cb4699acfbdc8))

### Performance
- Inline root node ([d4ea7ef](https://github.com/SwornSystems/wayfind/commit/d4ea7ef448213c8233f1e760b2c61a78f9714a5d))
- Only return parameter values ([f3a411d](https://github.com/SwornSystems/wayfind/commit/f3a411d88dd02a743a2da2fefd0b1a4ecaacabd8))

### Documentation
- Update benchmark results ([4d5f837](https://github.com/SwornSystems/wayfind/commit/4d5f837e72bcb2aadc9439cd897186852ee97f39))
- Reword intro ([bc9daa6](https://github.com/SwornSystems/wayfind/commit/bc9daa693a900ca01d2751209572aded0073beb3))
- Include benchmark summary ([e6f5d0d](https://github.com/SwornSystems/wayfind/commit/e6f5d0d42a17b3f776928183cfc3308235f2ff3e))

### Testing
- Cover additional edge cases ([fc4361c](https://github.com/SwornSystems/wayfind/commit/fc4361cea64b5419c3dee4cb49dee656dd285f89))

## [1.1.2](https://github.com/SwornSystems/wayfind/compare/v1.1.1...v1.1.2) - 2026-10-07

### Fixes
- Prevent whitespace in parameter names ([2d5c23d](https://github.com/SwornSystems/wayfind/commit/2d5c23d7f18c32de7654e7278f6ff540cf54e765))
- Keep static prefixes as UTF-8 ([cc466c6](https://github.com/SwornSystems/wayfind/commit/cc466c692dd2b0eac26a00e1788cca59fa1f6080))

### Performance
- Box end wildcard ([a432732](https://github.com/SwornSystems/wayfind/commit/a4327323e35d95df380d1e4ff16793c3b45cf51d))
- Use finder for needles ([2a224d4](https://github.com/SwornSystems/wayfind/commit/2a224d4b28e615bd489bba5d96a3aa94a39d838b))
- Only search suffix edges ([9b87a1d](https://github.com/SwornSystems/wayfind/commit/9b87a1d655027435896254c4412d6980d953c3b5))
- Skip duplicate segment end search ([5167c91](https://github.com/SwornSystems/wayfind/commit/5167c91510ff59dd20d2a500d174d91590c1c566))
- Remove unused boundary check ([d83d1d7](https://github.com/SwornSystems/wayfind/commit/d83d1d73c6d2dd132a9dffdcfa0bf5ab2c9041b2))

### Documentation
- Clarify routing limitations ([b400eae](https://github.com/SwornSystems/wayfind/commit/b400eae9371ba72d45ebfd39249e725566726613))

## [1.1.1](https://github.com/SwornSystems/wayfind/compare/v1.1.0...v1.1.1) - 2026-08-09

### Performance
- Store first byte inline ([b873ad4](https://github.com/SwornSystems/wayfind/commit/b873ad42d7547b3883be1874e125e77468e418e3))
- Move suffixes and reachable into state ([be0c462](https://github.com/SwornSystems/wayfind/commit/be0c46244b938006d44ef0d0194506bc0984434f))
- Iterative static walk ([b5a936e](https://github.com/SwornSystems/wayfind/commit/b5a936e1bbcbc4c580b142ba1f2fa7c8aaae36d3))
- Drop reachable check from dynamic segment ([9a94881](https://github.com/SwornSystems/wayfind/commit/9a948817c1b9ea29a6a9999fc09935f984018528))
- Pre-compute parameterized ([94f11b6](https://github.com/SwornSystems/wayfind/commit/94f11b6b12ec10c151fee2d9cd89ea739d0f91bb))

## [1.1.0](https://github.com/SwornSystems/wayfind/compare/v1.0.3...v1.1.0) - 2026-08-01

### Features
- Rename DuskSystems to SwornSystems ([0a9a891](https://github.com/SwornSystems/wayfind/commit/0a9a8919572de4273b475d5d2521a59d7e88b15a))

## [1.0.3](https://github.com/SwornSystems/wayfind/compare/v1.0.2...v1.0.3) - 2026-06-13

### Fixes
- Correct suffix boundaries order ([d338916](https://github.com/SwornSystems/wayfind/commit/d338916b0ea3d67dc84ad6790e4d4bb0458dcfbb))

### Performance
- Only memoize revisitable parameters ([4579fda](https://github.com/SwornSystems/wayfind/commit/4579fdaeead2b62b510a156328ea5468acc483a8))

### Testing
- Add inline wildcard coverage ([0536003](https://github.com/SwornSystems/wayfind/commit/0536003f9bb38b9d3b4bf6f0d3509b1e91ea099c))

## [1.0.2](https://github.com/SwornSystems/wayfind/compare/v1.0.1...v1.0.2) - 2026-06-10

### Fixes
- Correct handling of overlapping suffixes ([91030c7](https://github.com/SwornSystems/wayfind/commit/91030c774dfe1b3c544c6d83a599c00266991df8))

### Performance
- Replace SmallVec with custom storage ([3680375](https://github.com/SwornSystems/wayfind/commit/368037517939c282ef4f106026089b939c1c49db))
- Use smallvec for caps ([2e926f7](https://github.com/SwornSystems/wayfind/commit/2e926f7b878f7e909135c8b8a52359ef24e74228))
- Index search memos by ID ([0820f14](https://github.com/SwornSystems/wayfind/commit/0820f146e6fd1c53640369031baabc7a3cb66ee3))

### Testing
- Add overlapping suffix edge case ([3e51a65](https://github.com/SwornSystems/wayfind/commit/3e51a6556291fa295998ebcdbb461092f371b800))

## [1.0.1](https://github.com/SwornSystems/wayfind/compare/v1.0.0...v1.0.1) - 2026-05-11

### Performance
- Smarter reachability pruning ([9b29851](https://github.com/SwornSystems/wayfind/commit/9b2985168a31671218f8bb59a063a86c028211e7))

## [1.0.0](https://github.com/SwornSystems/wayfind/compare/v0.9.1...v1.0.0) - 2026-04-04

### Other

- Bump major version

## [0.9.1](https://github.com/SwornSystems/wayfind/compare/v0.9.0...v0.9.1) - 2026-04-04

### Added

- Introduce builder for router
- Track visited nodes
- Use path pruning and suffix matching during searches
- Add GitLab benches

### Fixed

- Skip invalid chars early
- Correct boundary check for wildcards
- Avoid UTF-8 costs during search

### Other

- Split up builder, compiler and router
- Flatten error type
- Avoid exposing smallvec in API
- Remove get functionality
- Remove delete functionality
- Tweak static search approach
- Prune non reachable
- Make use of `memchr` for string searching

## [0.9.0] - 2025-08-27

### Added

- Support `no-std` builds.
- `Router::get` and `Router::get_mut` methods to access data from pre-existing templates.

### Changed

- Raised MSRV from 1.63 to 1.85.
- Switch to Rust 2024 edition.
- Syntax for parameters has changed from `{name}` to `<name>`, to remove ambiguity with formatted strings.
- Parameter characters `<` and `>` can no longer be escaped, since they aren't valid URL characters anyways.
- Display no longer shows nodes storing data, since it was redundant.

### Removed

- Constraints are no longer supported.
- Optional groups are no longer supported.
- `Parameters` alias has been removed.

### Fixed

- Improved detection of structural conflicts.
- Corrected routing priority for inline parameters.

## [0.8.1] - 2025-01-07

### Fixed

- Remove required lifetime from router.

## [0.8.0] - 2025-01-07

### Changed

- The router no longer performs percent-decoding.
- Searches no longer error on any invalid UTF-8 parameters, instead acting as if the path doesn't match instead.
- Error messages are now more consistent.
- The term 'route' has been replaced with 'template'.
- Lowered MSRV from 1.66 to 1.63.

### Removed

- The `Routable` wrapper is no longer needed. The router uses strings for inserts.
- The `Path` wrapper is no longer needed. The router uses strings for searches.
- `EncodingError` has been removed.
- `PathError` has been removed.
- `RoutableError` has been removed.

### Fixed

- Priority logic now correctly prefers depth, then length, of templates.

## [0.7.0] - 2024-11-12

### Added

- Support builder pattern for constructing routables.

### Changed

- `Router` now requires an explicit lifetime.
- All routes now require a leading `/`.
- Router display no longer shows internal root node. Matchable nodes are now denoted by `[*]`.
- Route expander now converts empty routes `""` to `"/"`.
- `Parameters` lists make use of `smallvec` now.

### Removed

- Individual parameters are returned as tuples, rather than `Parameter`.

### Fixed

- Touching parameters are now correctly rejected.

## [0.6.0] - 2024-10-27

### Added

- Added support for optional groups in routes.
- Added support for inline wildcards.

### Changed

- Inserts and deletes should be much more efficient now.
- Syntax for escaping parameters has changed to use the `\` character.
- Route errors now have more consistent error messages.
- Duplicate route error now shows which route caused the conflict.
- Added priority ranking to routes.

### Removed

- Optional parameters have been replaced with optional groups.
- Optional trailing slashes have been replaced with optional groups.

## [0.5.0] - 2024-09-11

### Fixed

- Ensure routes can only be deleted via the exact same inserted route.

### Changed

- Router display is more compact now.

## [0.4.0] - 2024-09-11

### Added

- Optional trailing slashes are now supported.

### Fixed

- Route error messages are now correctly indented.

## [0.3.0] - 2024-09-11

### Added

- Optional parameters are now supported in routes.

### Changed

- Successful matches now return a flattened representation of node data.
- Route encoding errors now live in the encoding error enum.
- Router display now uses different characters to represent root and matchable nodes.

### Fixed

- Router delete method now checks for encoded routes.
- Be consistent with the use of terms "path" and "route".

## [0.2.1] - 2024-09-04

### Changed

- Added OCI example.

### Fixed

- Router display no longer relies on generic being displayable.

## [0.2.0] - 2024-08-29

### Changed

- Search method now returns a result.

### Removed

- Removed all usages of unsafe code.
- Removed smallvec dependency.

### Security

- Resolved incorrect unsafe usage in parameter extraction.

## [0.1.0] - 2024-08-29

### Added

- Initial implementation of `wayfind`.

[0.9.0]: https://github.com/SwornSystems/wayfind/compare/v0.8.1...v0.9.0
[0.8.1]: https://github.com/SwornSystems/wayfind/compare/v0.8.0...v0.8.1
[0.8.0]: https://github.com/SwornSystems/wayfind/compare/v0.7.0...v0.8.0
[0.7.0]: https://github.com/SwornSystems/wayfind/compare/v0.6.0...v0.7.0
[0.6.0]: https://github.com/SwornSystems/wayfind/compare/v0.5.0...v0.6.0
[0.5.0]: https://github.com/SwornSystems/wayfind/compare/v0.4.0...v0.5.0
[0.4.0]: https://github.com/SwornSystems/wayfind/compare/v0.3.0...v0.4.0
[0.3.0]: https://github.com/SwornSystems/wayfind/compare/v0.2.1...v0.3.0
[0.2.1]: https://github.com/SwornSystems/wayfind/compare/v0.2.0...v0.2.1
[0.2.0]: https://github.com/SwornSystems/wayfind/compare/v0.1.0...v0.2.0
[0.1.0]: https://github.com/SwornSystems/wayfind/releases/tag/v0.1.0
