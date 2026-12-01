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
| wayfind          |  90.5 µs |  127.3 µs |      0 |      0 B |
| matchit          | 121.3 µs |  163.4 µs |      1 |    128 B |
| xitca-router     | 138.3 µs |  191.0 µs |    103 | 13.18 KB |
| path-tree        | 187.6 µs |  250.3 µs |      0 |      0 B |
| ntex-router      | 197.8 µs |  263.3 µs |    103 | 16.48 KB |
| route-recognizer |   1.0 ms |    1.2 ms |   3596 | 195.6 KB |
| actix-router     |  34.7 ms |   43.4 ms |   6934 | 447.4 KB |

#### String Parameters

| Library          | `x86_64` | `aarch64` | Allocs |   Memory |
|:-----------------|---------:|----------:|-------:|---------:|
| wayfind          | 113.7 µs |  148.9 µs |    103 |  6.46 KB |
| xitca-router     | 156.3 µs |  214.1 µs |    206 | 26.36 KB |
| matchit          | 170.6 µs |  227.6 µs |    104 | 13.31 KB |
| ntex-router      | 219.2 µs |  290.2 µs |    206 | 29.66 KB |
| path-tree        | 251.0 µs |  319.5 µs |    103 | 13.18 KB |
| route-recognizer |   1.1 ms |    1.3 ms |   3699 | 208.8 KB |
| actix-router     |  34.6 ms |   43.4 ms |   7037 | 460.6 KB |

### `path-tree` inspired benches

In a router of 320 templates, benchmark matching 80 paths.

#### Default

| Library          | `x86_64` | `aarch64` | Allocs |   Memory |
|:-----------------|---------:|----------:|-------:|---------:|
| wayfind          |  57.6 µs |   77.4 µs |      0 |      0 B |
| matchit          |  88.1 µs |  114.5 µs |     81 | 10.36 KB |
| xitca-router     |  94.8 µs |  125.6 µs |    150 | 18.06 KB |
| path-tree        | 110.8 µs |  152.1 µs |      0 |      0 B |
| ntex-router      | 125.0 µs |  166.0 µs |     58 |  9.28 KB |
| route-recognizer | 947.4 µs |    1.1 ms |   2813 | 184.2 KB |
| actix-router     |  11.7 ms |   14.8 ms |   2142 | 121.4 KB |

#### String Parameters

| Library          | `x86_64` | `aarch64` | Allocs |   Memory |
|:-----------------|---------:|----------:|-------:|---------:|
| wayfind          |  70.7 µs |   89.5 µs |     58 |  2.53 KB |
| xitca-router     | 104.8 µs |  138.1 µs |    208 | 25.49 KB |
| matchit          | 112.7 µs |  149.2 µs |    139 | 17.79 KB |
| ntex-router      | 136.7 µs |  179.6 µs |    116 | 16.70 KB |
| path-tree        | 138.9 µs |  183.5 µs |     58 |  7.42 KB |
| route-recognizer | 961.6 µs |    1.1 ms |   2871 | 191.6 KB |
| actix-router     |  11.8 ms |   14.8 ms |   2200 | 128.8 KB |

## License

Licensed under the terms of both the [MIT License](LICENSE-MIT) and the [Apache License (Version 2.0)](LICENSE-APACHE).

## Inspirations

- [poem](https://github.com/poem-web/poem): Initial experimentations started out as a Poem router fork
- [matchit](https://github.com/ibraheemdev/matchit): Performance leader among pre-existing routers
- [path-tree](https://github.com/viz-rs/path-tree): Extensive testing and router display feature
