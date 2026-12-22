# Security

This library is unaudited research software. Keep it out of production. Report a concern privately through
[GitHub](https://github.com/jiayaoqijia/mime-rattle/security/advisories/new). Include revisions, synthetic
input and expected and actual results. Keep credentials, real traffic and personal data out of reports.

## Handling input

- Cap the input length before parsing. Parsing and rendering allocate memory proportional to input size.
- Pass exactly one parameter-free media type. Splitting an arbitrary header on a comma or semicolon can
  misinterpret quoted values. Reject unsupported syntax or use a full header parser.
- Check the entire normalized value against your application's allowlist. The parser treats stars as ordinary
  characters. A suffix alone says nothing about whether the caller can safely handle the content.
- Validate untrusted payloads independently. A successful parse does not validate the file, encoding, origin,
  registered status or safety of the content.

Read the [proof boundary](SOUNDNESS.md) for the assumptions and exclusions.
