# lib-mh

Version 0.1.0

Rust implementation of the libpHash 576-bit Marr–Hildreth image fingerprint.

| Reference | Median time saved | Speedup range | Rust faster | Exact matches |
| --- | ---: | ---: | ---: | ---: |
| pHash | **89.85%** | 5.56×–15.39× | 6/6 | 6/6 |

Each case counts equally in the median. [See per-input timings and resource use](#performance).

## Usage

Add the library to a Rust project with Cargo.

```sh
cargo add --git https://github.com/3esmit/rust-lib-mh.git --branch release/0.1 lib-mh
```

```rust
use lib_mh::Rgb;

let rgb = vec![127; 64 * 64 * 3];
let image = Rgb { width: 64, height: 64, pixels: &rgb };
let signature = lib_mh::hash(&image).unwrap();
```

Pass one decoded `Rgb` image with each dimension between 1 and 1024 pixels. Supply exactly `width * height * 3` bytes of packed RGB8 in row-major order, with orientation already applied.

The `Vec<String>` contains one 576-bit hash encoded as 144 hexadecimal digits. Compare the decoded bits by Hamming distance.

The filter uses alpha 2 and level 1 on a 512×512 image. Each of 64 neighborhoods contributes nine bits by comparing block sums against the local mean. A uniform filter response yields all zeros.

Filter weights use single precision throughout, matching libpHash’s `GetMHKernel`. Computing them in double precision and rounding only at the end can flip bits on inputs with nearly equal block sums, such as a one-pixel checkerboard.

## Release builds

The [release workflow](.github/workflows/release.yml) builds and tests this package with Rust 1.90.0 on Linux and macOS (x86-64 and ARM64) and Windows (x86-64 MSVC). Pull requests and manual runs produce one archive per target in GitHub Actions.

Every target uses the same generated `Cargo.lock` for a given run. Each archive contains the source tree and lockfile in `source/`, the library and its Rust dependencies in `lib/`, and the compiler details in `rustc.txt`. Prebuilt `.rlib` files require the matching target and Rust toolchain. To rebuild from source, run `cargo build --release --locked --all-features` in `source/`.

Pushing a new tag matching the package version (for example, `v1.2.3` for version `1.2.3`) creates a draft GitHub release with all five archives and `SHA256SUMS` after all builds pass. Review the draft before publishing.

## Performance

Times are medians per call. Time saved is the difference between the reference and Rust times divided by the reference time. Speedup is the reference time divided by the Rust time. Values above 1× favor Rust.

### `hash` vs. pHash

| Input | Time vs. reference | Speedup | Rust (µs) | Reference (µs) |
| --- | ---: | ---: | ---: | ---: |
| 64×64 noise | **93.50% less** | 15.39× | 16,163.247 | 248,742.805 |
| 512×512 noise | **91.17% less** | 11.33× | 20,762.521 | 235,188.115 |
| 512×512 pattern | **83.20% less** | 5.95× | 21,065.562 | 125,385.727 |
| 640×480 noise | **91.40% less** | 11.63× | 26,282.179 | 305,626.483 |
| 640×480 noise B | **82.02% less** | 5.56× | 23,898.307 | 132,903.211 |
| 1024×1024 noise | **88.54% less** | 8.72× | 40,464.771 | 353,016.402 |

<details>
<summary>hash — latency, throughput, CPU, memory, allocations and I/O</summary>

Each row uses 51 warm Rust calls and 21 reference calls. CPU is mean process time per call. Peak RSS includes the input, libraries and runtime. PSS counts a proportional share of resident pages. VM includes virtual reservations.

| Input | Rust p95 µs | Ref p95 µs | Rust calls/s |
| --- | ---: | ---: | ---: |
| 64×64 noise | 27,961 | 465,769 | 61.87 |
| 512×512 noise | 27,383 | 247,128 | 48.16 |
| 512×512 pattern | 29,562 | 206,100 | 47.47 |
| 640×480 noise | 157,450 | 397,572 | 38.05 |
| 640×480 noise B | 36,926 | 190,396 | 41.84 |
| 1024×1024 noise | 50,505 | 473,423 | 24.71 |

| Input | CPU µs | Ref CPU µs | Peak RSS MiB | Ref RSS MiB | End PSS MiB | Peak VM MiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 25,435 | 286,955 | 4.14 | 4.21 | 1.28 | 9.55 |
| 512×512 noise | 21,276 | 237,312 | 5.55 | 5.73 | 2.22 | 11.00 |
| 512×512 pattern | 24,056 | 144,331 | 5.53 | 5.74 | 2.18 | 11.00 |
| 640×480 noise | 23,438 | 258,304 | 5.75 | 6.27 | 2.35 | 11.03 |
| 640×480 noise B | 22,772 | 138,000 | 5.63 | 6.23 | 2.29 | 11.03 |
| 1024×1024 noise | 43,010 | 292,728 | 8.00 | 12.34 | 5.39 | 14.25 |

Each heap column is in bytes. The allocation counts separate new allocations and reallocations. Growth sums requests plus positive resize increments. Output is live heap held by the returned value.

| Input | Input B | First peak | Warm peak | Alloc / realloc | Growth | Output |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 12,288 | 2,392,064 | 2,392,064 | 9 / 4 | 2,429,480 | 168 |
| 512×512 noise | 786,432 | 2,392,064 | 2,392,064 | 9 / 4 | 2,918,696 | 168 |
| 512×512 pattern | 786,432 | 2,392,064 | 2,392,064 | 9 / 4 | 2,918,696 | 168 |
| 640×480 noise | 921,600 | 2,392,064 | 2,392,064 | 9 / 4 | 2,947,880 | 168 |
| 640×480 noise B | 921,600 | 2,392,064 | 2,392,064 | 9 / 4 | 2,947,880 | 168 |
| 1024×1024 noise | 3,145,728 | 2,392,064 | 2,392,064 | 9 / 4 | 3,969,320 | 168 |

The first call includes lazy initialization. The last two columns count minor page faults and involuntary context switches across the CPU batch. The rate uses the supplied input bytes.

| Input | First µs | MiB/s | User µs | System µs | CPU use | Batch calls | Faults | Switches |
| --- | ---: | ---: | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 16,965 | 0.725 | 23,006 | 2428.4 | 100.00% | 7 | 5481 | 0 |
| 512×512 noise | 20,844 | 36.12 | 19,622 | 1653.7 | 100.00% | 7 | 6321 | 1 |
| 512×512 pattern | 32,250 | 35.60 | 19,703 | 4353.6 | 100.00% | 7 | 6321 | 1 |
| 640×480 noise | 30,624 | 33.44 | 21,977 | 1461.4 | 100.00% | 7 | 6370 | 0 |
| 640×480 noise B | 33,699 | 36.78 | 19,262 | 3509.7 | 100.00% | 7 | 6370 | 1 |
| 1024×1024 noise | 41,540 | 74.14 | 38,778 | 4232.4 | 99.82% | 7 | 5026 | 2 |

Initial RSS includes the input. Private memory and the mapped stack are end-of-batch values. Retained bytes count live heap after dropping the first result, including any lazy tables.

| Input | Initial RSS MiB | End RSS MiB | Private MiB | Mapped stack KiB | Retained B |
| --- | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 1.73 | 2.00 | 1.23 | 132 | 0 |
| 512×512 noise | 2.67 | 2.94 | 2.16 | 132 | 0 |
| 512×512 pattern | 2.64 | 2.91 | 2.13 | 132 | 0 |
| 640×480 noise | 2.87 | 3.07 | 2.30 | 132 | 0 |
| 640×480 noise B | 2.75 | 3.02 | 2.24 | 132 | 0 |
| 1024×1024 noise | 4.85 | 6.12 | 5.35 | 132 | 0 |

Disk traffic, block I/O operations and scheduling counters below cover the full CPU batch. Swap is measured at the end.

| Input | Read B | Write B | Blocks in / out | Major faults | Voluntary switches | Swap KiB |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| 64×64 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 512×512 pattern | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 640×480 noise B | 0 | 0 | 0 / 0 | 0 | 0 | 0 |
| 1024×1024 noise | 0 | 0 | 0 / 0 | 0 | 0 | 0 |

</details>

<details>
<summary>Measurement method</summary>

Tests used Rust 1.90.0 in release mode on Linux x86-64 with an Intel Xeon Platinum 8370C. Each process used one logical CPU. Different inputs could run concurrently.

Noise uses NumPy 2.3.5 with a fresh default_rng(51979) for each RGB size. Noise B uses seed 7917. The pattern combines gradients, XOR and products of pixel coordinates. Rust returns hexadecimal strings. The reference timing excludes conversion to hexadecimal.

The Rust timer covers the public call on in-memory input after five warm-ups. It excludes startup, input loading, result checks and destruction. The CPU batch includes result destruction. Calls/s is the reciprocal of the median. The p95 column uses nearest rank.

A separate Rust executable measures live heap bytes above the pre-call baseline. Input, stack space and allocator overhead are excluded. All 11 warm allocation checks agreed. Exact agreement applies to the inputs and reference profiles shown.

</details>

## Implementation notes

The resize transposes its output after each pass so both axes can use the same row filter. Padding the input rows lets the compiler vectorize correlation across adjacent pixels while preserving the order of the 289 additions for each response. After finding the global response range, Rust normalizes and sums only the 576 blocks used by the hash, avoiding the reference’s separate crops for all 961 blocks.

### Lossless index storage

An index can store each 144-digit hexadecimal value as 72 bytes, halving the payload. Keep the original byte order and restore leading zeros when formatting the string.

## Development

Run `cargo test --all-features` with Rust 1.90 or later.

## References

- [pHash reference source](https://github.com/aetilius/pHash/tree/e5bdad184f88c6d0e43f188c634b5e2e10ab7779/src)

## Origin and license

This Rust implementation is licensed under [AGPL-3.0-or-later](https://github.com/3esmit/rust-lib-mh/blob/main/LICENSE).
