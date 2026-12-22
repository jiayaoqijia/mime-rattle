<p align="center"><img src="docs/logo.svg" width="112" alt="Type, slash, subtype and suffix" /></p>
<h1 align="center">mime-rattle</h1>
<p align="center"><strong>Parse a media type and recover the same parts after rendering</strong><br />
Parameter-free media types from
<a href="https://docs.rs/mime/0.3.18/mime/">mime 0.3.18</a> in
<a href="https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56">Rattle</a></p>
<p align="center">
  <a href="#formal-verification">
    <img src="https://img.shields.io/badge/round%20trip-proved-18634b" alt="Round trip proved" /></a>
  <a href="#tests"><img src="https://img.shields.io/badge/test%20cases-205405-255da3" alt="205,405 cases" /></a>
  <a href="#security"><img src="https://img.shields.io/badge/status-unaudited-orange" alt="Unaudited research" /></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-GPL--3.0--only-blue" alt="GPL-3.0-only" /></a>
</p>
<p align="center">
  <a href="#quickstart">Quickstart</a> · <a href="#formal-verification">Proofs</a> ·
  <a href="#design">Design</a> · <a href="#api">API</a> · <a href="#tests">Tests</a> ·
  <a href="#benchmarks">Benchmarks</a>
</p>

> [!WARNING]
> This is unaudited research software. Keep it out of production. Rattle is a research preview.

In `Application/Problem+JSON`, the subtype is `problem` and the structured suffix is `json`.
The [checked caller](example/src/main.rt) parses the input, renders lowercase bytes and parses them
again. The result has exactly the original components. A rejected input stays rejected.

```rust
let item = normalize_and_reparse(b"Application/Problem+JSON").unwrap();
assert!(item.type_() == b"application");
assert!(item.subtype() == b"problem");
assert!(item.suffix().unwrap() == b"json");
assert!(item.essence().as_slice() == b"application/problem+json");
assert!(parse(b"text/plain; charset=utf-8").is_none());
```

| Evidence | Scope |
|:--|:--|
| Proved | Acceptance, rejection, lowercase components, rendering and a round trip against the model. |
| Tested | 205,405 cases, including a comparison with Rust mime 0.3.18 on shared inputs. |
| Missing | Parameters, media range evaluation, lists of types and validation against a registry. |

## Features

- Accept a single `type/subtype` or `type/subtype+suffix`. Every component must be nonempty.
- Fold ASCII uppercase letters while reading the input. Borrow the resulting components without further copies.
- Return a fresh byte vector for the complete lowercase essence, including the suffix if present.
- Reject trailing data, whitespace, non-ASCII bytes and misplaced delimiters.

## Quickstart

Use x86-64 Linux with Git, Cargo, rustup, Python 3 and Bazel 9.3.1. See the
[Rattle guide](https://github.com/anthropics/rattle/blob/3237c1496bb7566637d2bacf51c67d8c984d4e56/rattle/README.md).
If you already built this revision, start at the second clone in the same parent directory.

```bash
git clone https://github.com/anthropics/rattle.git
git -C rattle checkout 3237c1496bb7566637d2bacf51c67d8c984d4e56
(cd rattle/antt && rustup target add x86_64-unknown-linux-musl)
(cd rattle/rattle && ./bootstrap.sh)

git clone https://github.com/jiayaoqijia/mime-rattle.git
cd mime-rattle
bazel build //...
bazel run //example
mkdir -p tests/vectors
(cd tests/oracle && cargo run --release -- ../vectors/mime.bin)
bazel run //tests/vector_test -- "$PWD/tests/vectors/mime.bin"
```

Look for a zero build exit, `Checked application/problem+json` and `vector_test: 205405 passed, 0 failed`.

## Formal verification

For every input that the parser accepts, rendering and reparsing gives the same type, subtype and optional
suffix. The equality is over the parsed fields. Original capitalization can disappear.

```mermaid
flowchart LR
    A["Application/Problem+JSON"] --> P[Parse]
    P --> V["application · problem · json"]
    V --> E[Render]
    E --> B["application/problem+json"]
    B --> R[Parse again]
    R --> V
```

### What is proved

- All five public functions are total. Their [contracts](mime/src/lib.rt) need no caller preconditions.
- The parser returns exactly the [model's answer](mime/specs/Lib.antt) on every byte sequence.
  The accessors and renderer return the specified components and bytes.
- [Case folding](mime/specs/Laws.antt) preserves the component alphabet. Folding twice gives the same
  result as folding once. A normalized component scans back to itself up to any non-token boundary.
- The parser's round-trip contract uses that property at both delimiters and the end of input.
  The [example](example/src/main.rt) checks that the executable operations compose.

### What the proofs rest on

The grammar is a hand translation. The proofs assume the Rattle toolchain, AnTT, standard library
contracts and sufficient resources. [SOUNDNESS.md](SOUNDNESS.md) explains the proof and its limits.

### What it took

The library has 80 lines of implementation, 15 of contracts, 36 of model definitions and 54 of proofs.
The counts exclude comments, blank lines, drivers and the example.

## Design

Every component uses the same scanner. It consumes the longest run of
[HTTP token characters](https://www.rfc-editor.org/rfc/rfc9110.html#section-5.6.2) excluding plus.
The scanner leaves the next byte untouched. The caller decides whether that byte can occur here.

```mermaid
flowchart TD
    A[Scan type] --> B{Nonempty and followed by slash?}
    B -->|no| N[Reject]
    B -->|yes| C[Scan subtype]
    C --> D{Nonempty?}
    D -->|no| N
    D -->|yes| E{Next byte}
    E -->|end| S[Return type and subtype]
    E -->|plus| F[Scan suffix]
    E -->|other| N
    F --> G{Nonempty and at end?}
    G -->|no| N
    G -->|yes| H[Return all three components]
```

## API

| Call | Result |
|:--|:--|
| `mime::parse(input: &[u8])` | `Option<Mime>` for one entire input |
| `m.type_()` | `&[u8]` before the slash |
| `m.subtype()` | `&[u8]` after the slash and before any plus |
| `m.suffix()` | `Option<&[u8]>` after the plus |
| `m.essence()` | `Vec<u8>` containing the normalized media type |

The parsed value owns the lowercase components. The Rust crate exposes names and a borrowed `essence_str()`.
This port exposes byte slices and builds the complete essence on request. Errors share one `None` outcome.

## What is missing

[RFC 9110](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.3.1) also permits parameters and
uses plus as a token character. This parser reserves a single plus for a suffix. It excludes parameters,
quoted values, empty components, a plus in the type and additional pluses.
[The Rust parser](https://github.com/hyperium/mime/blob/89e3ef41c4b890a68a6ec002980ab14bff61d3d8/src/parse.rs)
accepts forms such as `t/` and `t/a+b+c`. It splits the latter at the last plus.

Stars are ordinary characters here. There is no wildcard matching, parameter lookup, header iteration,
charset processing, media type registration check or payload validation.

## AI skill

The [skill](skills/mime-rattle/SKILL.md) covers the Bazel dependency, parsing and proofs.
Plugin metadata lives in [.claude-plugin](.claude-plugin).

## Layout

| Path | Contents |
|:--|:--|
| [mime](mime) | Implementation, contracts, model and proofs |
| [example](example) | Checked caller and executable example |
| [tests](tests) | Rust reference generator and comparison driver |
| [bench](bench) | Shared timing loop and both drivers |

## Tests

The [generator](tests/oracle/src/main.rs) applies an independent grammar check and runs the Rust parser
on all UTF-8 inputs. The [driver](tests/vector_test/src/main.rs) checks 205,405 results.

| Cases | Expected behavior |
|--:|:--|
| 79,569 | Both accept. Compare type, subtype, suffix and rendered bytes, then reparse. |
| 22,755 | Both reject. |
| 425 | Rust accepts a form excluded by the selected grammar. Rattle rejects. |
| 102,656 | The input cannot be a Rust string. Rattle rejects the bytes. |

The corpus covers all byte pairs in `x/y` and `X/x+y`, where lowercase letters stand for variable bytes.
It replaces each byte of two samples with all 256 possibilities and tries each proper prefix.
A deterministic generator adds 65,536 mixed-case inputs spanning 1 through 128 bytes per type and subtype.
Explicit cases include controls, parameters, repeated separators and very long names.

### Planted bugs

Each of these twelve edits was tested alone. Eleven left a result contract open.
Skipping the fold in the scanner left the loop invariant open. Each `bazel build //mime` exited 1,
and the original code built successfully before and after the edits.

| Function | Independent edits |
|:--|:--|
| `token` | Exclude apostrophe. |
| `lower` | Add 31 to uppercase letters. |
| `scan` | Save the original byte without folding. |
| `parse` | Expect a star at the slash. Expect a star at the plus. Allow an empty suffix. |
| `type_` | Return the subtype. |
| `subtype` | Return the type. |
| `suffix` | Return the subtype for a present suffix. Check the type for emptiness. |
| `essence` | Emit a space for the slash. Append the subtype in place of the suffix. |

## Benchmarks

Nanoseconds per 1,000 successful parses including allocation and dropping the result. The
[shared loop](bench/src/times.rs) takes the best of seven runs of 100,000 calls on an Intel Xeon
2.20 GHz Linux guest. Input strings are ready before timing.

| Input | Rattle | Rust 1.97.1 + LTO | Rust + LTO + AVX2 |
|:--|--:|--:|--:|
| `text/plain` | 62,451 | 40,409 | 53,209 |
| `Application/Problem+JSON` | 108,131 | 59,865 | 67,213 |
| Spreadsheet type, 65 bytes | 218,940 | 115,358 | 115,632 |

Rattle was slower on all three inputs, taking about 1.5 to 1.9 times the default Rust time.
It allocates separate vectors for the components. Rust stores one lowercase string with offsets.
Results vary with machine load.

```bash
bazel run //bench
(cd bench/rust && cargo run --release)
(cd bench/rust && RUSTFLAGS="-C target-feature=+avx2" cargo run --release)
```

## FAQ

**Can I pass a whole Content-Type field value?** Only if it is already a bare media type.
A value containing a parameter such as `charset=utf-8` is rejected.

**Does a JSON suffix prove the payload contains JSON?** No. The parser reads a media type only.
Use a separate decoder and validate the decoded data.

## Security

Limit the input length before parsing. See [SECURITY.md](SECURITY.md) for safe handling and private reporting.

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the review checklist and Linux build steps.

## License and credits

New work is [GPL-3.0-only](LICENSE). Thanks to the authors of mime and Rattle.
See [THIRD_PARTY.md](THIRD_PARTY.md) for the reference version and licenses.
