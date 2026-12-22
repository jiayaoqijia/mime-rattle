---
name: mime-rattle
description: Parse a parameter-free media type in Rattle, inspect its subtype and structured suffix, and prove that rendering and reparsing preserve the normalized value.
license: GPL-3.0-only
---

Read the [API](../../README.md#api) and [proof boundary](../../SOUNDNESS.md).
In an initialized project with the Awesome Rattle catalog, use `rattle-pkg add mime` once the package
is listed. The Bazel dependency is `@mime_rattle//mime:mime`. Keep one shared Rattle module.

1. Limit input size first. Pass a single byte slice to `mime::parse`. Treat `None` as rejection.
   Supply a parameter-free essence only. An arbitrary HTTP field may contain quotes or parameters and
   requires a separate parser.
2. Borrow `type_()`, `subtype()` and the optional `suffix()` from the parsed value. Expect lowercase ASCII.
   In `image/svg+xml`, the subtype is `svg` and the suffix is `xml`.
3. Use `essence()` for a normalized byte vector including both separators where present.
   Check the full value against a policy. A suffix alone cannot establish safe content handling.
4. For a proof, start with the [checked caller](../../example/src/main.rt) and
   [round-trip theorem](../../mime/specs/Laws.antt). Handle failure before rendering.
   Do not assume that rendering reproduces the original capitalization.

Run the [quickstart](../../README.md#quickstart) on x86-64 Linux. Keep proof verdicts separate from
Rust comparison counts. This port is unaudited research software.
