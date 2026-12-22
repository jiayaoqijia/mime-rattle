# Contributing

Use [private reporting](SECURITY.md) for security issues. Keep examples synthetic.

1. Identify the relevant [HTTP grammar](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.3.1) and
   the matching rule in [the model](mime/specs/Lib.antt).
2. Include a positive case, a malformed case and a mixed-case rendering example. Document any Rust difference.
3. Preserve the exact parser contract and round-trip law. Explain any change in scope.
4. Run the [quickstart](README.md#quickstart) on x86-64 Linux. Share the build exit status and comparison counts.
   Run both timing drivers on the same host when changing performance.

Contribute under GPL-3.0-only. Record third-party material and licenses in [THIRD_PARTY.md](THIRD_PARTY.md).
