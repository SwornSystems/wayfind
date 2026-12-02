![license: MIT/Apache-2.0](https://img.shields.io/badge/license-MIT%2FApache--2.0-blue.svg)
[![crates.io](https://img.shields.io/crates/v/wayfind)](https://crates.io/crates/wayfind)
[![documentation](https://docs.rs/wayfind/badge.svg)](https://docs.rs/wayfind)

![rust: 1.88+](https://img.shields.io/badge/rust-1.88+-orange.svg)
![`unsafe`: forbidden](https://img.shields.io/badge/unsafe-forbidden-success.svg)
![`wasm`: compatible](https://img.shields.io/badge/wasm-compatible-success.svg)
![`no-std`: compatible](https://img.shields.io/badge/no--std-compatible-success.svg)

[![codecov](https://codecov.io/gh/SwornSystems/wayfind/graph/badge.svg)](https://app.codecov.io/gh/SwornSystems/wayfind)
[![codspeed](https://img.shields.io/endpoint?url=https://codspeed.io/badge.json)](https://app.codspeed.io/SwornSystems/wayfind)

# `wayfind`

A speedy, flexible router for Rust.

## Why another router

`wayfind` is the fastest Rust router according to our benchmarks.
It achieves this without compromising on features.
In fact, it offers more routing capabilities than most Rust routers in use.

This includes inline parameters and mid-route wildcards, expressive enough to handle [Ruby on Rails](https://guides.rubyonrails.org/routing.html) routes or those of the [OCI Distribution Specification](https://github.com/opencontainers/distribution-spec/blob/main/spec.md).

## Showcase

```toml
[dependencies]
wayfind = "*"
```

```rust
use std::error::Error;

use wayfind::RouterBuilder;

let mut builder = RouterBuilder::new();
builder.insert("/v2", "end-1")?;
builder.insert("/v2/<*name>/blobs/<algorithm>:<hash>", "end-2")?;
builder.insert("/v2/<*name>/manifests/<reference>", "end-3")?;
builder.insert("/v2/<*name>/blobs/uploads", "end-4a")?;
builder.insert("/v2/<*name>/blobs/uploads/<reference>", "end-5")?;
builder.insert("/v2/<*name>/tags/list", "end-8a")?;
builder.insert("/v2/<*name>/referrers/<algorithm>:<hash>", "end-12a")?;

let router = builder.build();

let search = router.search("/v2").unwrap();
assert_eq!(search.data(), &"end-1");
assert_eq!(search.parameters(), &[]);

let search = router.search("/v2/myorg/myrepo/blobs/sha256:2c26b46b68ff").unwrap();
assert_eq!(search.data(), &"end-2");
assert_eq!(search.parameters(), &[
    ("name", "myorg/myrepo"),
    ("algorithm", "sha256"),
    ("hash", "2c26b46b68ff"),
]);

let search = router.search("/v2/myorg/myrepo/manifests/latest").unwrap();
assert_eq!(search.data(), &"end-3");
assert_eq!(search.parameters(), &[
    ("name", "myorg/myrepo"),
    ("reference", "latest"),
]);

let search = router.search("/v2/myorg/myrepo/blobs/uploads").unwrap();
assert_eq!(search.data(), &"end-4a");
assert_eq!(search.parameters(), &[
    ("name", "myorg/myrepo"),
]);

let search = router.search("/v2/myorg/myrepo/blobs/uploads/e361beb4-576f").unwrap();
assert_eq!(search.data(), &"end-5");
assert_eq!(search.parameters(), &[
    ("name", "myorg/myrepo"),
    ("reference", "e361beb4-576f"),
]);

let search = router.search("/v2/myorg/myrepo/tags/list").unwrap();
assert_eq!(search.data(), &"end-8a");
assert_eq!(search.parameters(), &[
    ("name", "myorg/myrepo"),
]);

let search = router.search("/v2/myorg/myrepo/referrers/sha256:2c26b46b68ff").unwrap();
assert_eq!(search.data(), &"end-12a");
assert_eq!(search.parameters(), &[
    ("name", "myorg/myrepo"),
    ("algorithm", "sha256"),
    ("hash", "2c26b46b68ff"),
]);

println!("{router}");
Ok::<_, Box<dyn Error>>(())
```

```text
/v2
╰─ /
   ╰─ <*name>
      ╰─ /
         ├─ blobs/
         │  ├─ uploads
         │  │  ╰─ /
         │  │     ╰─ <reference>
         │  ╰─ <algorithm>
         │     ╰─ :
         │        ╰─ <hash>
         ├─ manifests/
         │  ╰─ <reference>
         ├─ referrers/
         │  ╰─ <algorithm>
         │     ╰─ :
         │        ╰─ <hash>
         ╰─ tags/list
```

## Implementation Details

`wayfind` stores routes in a compressed radix trie.

When searching, each node tries its children in priority order:
1. static
2. dynamic
3. wildcard

All parameters are lazy, consuming as little of the path as possible.
Parameters never match an empty string.

### Limitations

Routing ends on first match, not necessarily best match.
Some matches can surprise you as a result.

In the following router:

```text
/api/
├─ <version>
│  ╰─ /
│     ╰─ <*rest>
╰─ <*path>
   ╰─ /help
```

The path `/api/docs/help` would match the first route, not the second.
Even though the second is ~arguably~ more specific.

## Performance

`wayfind` is competitive with the fastest Rust routers across all benchmarks we run.

For all benchmarks, we convert any extracted parameters to strings.

All routers offer a way to return parameters as strings, but some delay the actual UTF-8 decoding until post-search.

| Library          | Percent Decoding | String Parameters |
|:-----------------|:----------------:|:-----------------:|
| wayfind          | no               | yes               |
| actix-router     | partial          | yes               |
| matchit          | no               | delayed           |
| ntex-router      | partial          | yes               |
| path-tree        | no               | delayed           |
| route-recognizer | no               | yes               |
| xitca-router     | no               | yes               |

As such, we offer 2 sets of results per benchmark:
- one with the default behaviour of the router.
- one iterating over the parameters as `(&str, &str)`.

See the live results at: https://app.codspeed.io/SwornSystems/wayfind/benchmarks

### `matchit` inspired benches

In a router of 130 templates, benchmark matching 130 paths.

#### Default

| Library          | `x86_64` | `aarch64` | Allocs |   Memory |
|:-----------------|---------:|----------:|-------:|---------:|
| wayfind          |  89.8 µs |  127.3 µs |      0 |      0 B |
| matchit          | 121.3 µs |  162.7 µs |      1 |    128 B |
| xitca-router     | 138.4 µs |  191.5 µs |    103 | 13.18 KB |
| path-tree        | 188.0 µs |  250.2 µs |      0 |      0 B |
| ntex-router      | 196.7 µs |  263.2 µs |    103 | 16.48 KB |
| route-recognizer |   1.0 ms |    1.2 ms |   3596 | 195.6 KB |
| actix-router     |  35.1 ms |   44.0 ms |   6934 | 447.4 KB |

#### String Parameters

| Library          | `x86_64` | `aarch64` | Allocs |   Memory |
|:-----------------|---------:|----------:|-------:|---------:|
| wayfind          |  99.9 µs |  139.6 µs |      0 |      0 B |
| xitca-router     | 142.7 µs |  197.0 µs |    103 | 13.18 KB |
| matchit          | 156.2 µs |  210.7 µs |      1 |    128 B |
| ntex-router      | 203.6 µs |  274.6 µs |    103 | 16.48 KB |
| path-tree        | 231.2 µs |  300.3 µs |      0 |      0 B |
| route-recognizer |   1.1 ms |    1.2 ms |   3596 | 195.6 KB |
| actix-router     |  35.1 ms |   44.1 ms |   6934 | 447.4 KB |

### `path-tree` inspired benches

In a router of 320 templates, benchmark matching 80 paths.

#### Default

| Library          | `x86_64` | `aarch64` | Allocs |   Memory |
|:-----------------|---------:|----------:|-------:|---------:|
| wayfind          |  57.4 µs |   77.1 µs |      0 |      0 B |
| matchit          |  87.2 µs |  113.9 µs |     81 | 10.36 KB |
| xitca-router     |  95.2 µs |  125.8 µs |    150 | 18.06 KB |
| path-tree        | 110.7 µs |  152.0 µs |      0 |      0 B |
| ntex-router      | 125.5 µs |  165.2 µs |     58 |  9.28 KB |
| route-recognizer | 961.5 µs |    1.1 ms |   2905 | 201.7 KB |
| actix-router     |  11.9 ms |   15.0 ms |   2142 | 121.4 KB |

#### String Parameters

| Library          | `x86_64` | `aarch64` | Allocs |   Memory |
|:-----------------|---------:|----------:|-------:|---------:|
| wayfind          |  62.7 µs |   84.9 µs |      0 |      0 B |
| xitca-router     |  96.9 µs |  128.4 µs |    150 | 18.06 KB |
| matchit          | 104.6 µs |  139.5 µs |     81 | 10.36 KB |
| ntex-router      | 128.0 µs |  171.5 µs |     58 |  9.28 KB |
| path-tree        | 128.1 µs |  172.2 µs |      0 |      0 B |
| route-recognizer | 965.4 µs |    1.1 ms |   2905 | 201.7 KB |
| actix-router     |  11.9 ms |   15.0 ms |   2142 | 121.4 KB |

## License

Licensed under the terms of both the [MIT License](LICENSE-MIT) and the [Apache License (Version 2.0)](LICENSE-APACHE).

## Inspirations

- [poem](https://github.com/poem-web/poem): Initial experimentations started out as a Poem router fork
- [matchit](https://github.com/ibraheemdev/matchit): Performance leader among pre-existing routers
- [path-tree](https://github.com/viz-rs/path-tree): Extensive testing and router display feature
