# Third-party material

The reference for the API and Rust comparison is
[mime 0.3.18](https://crates.io/crates/mime/0.3.18) from
[hyperium/mime](https://github.com/hyperium/mime/tree/89e3ef41c4b890a68a6ec002980ab14bff61d3d8),
available under [MIT](licenses/mime/LICENSE-MIT) or [Apache-2.0](licenses/mime/LICENSE-APACHE).
Both license texts accompany this repository. Only the Rust comparison and timing programs depend on the crate.
Its published archive has SHA-256 `d5848f5a9e8117cf94f2f90faac24a87ff81600ff8628c1e3deaab572e76bfa1`.

The implementation and specifications use the grammar in
[RFC 9110 sections 5.6.2](https://www.rfc-editor.org/rfc/rfc9110.html#section-5.6.2) and
[8.3.1](https://www.rfc-editor.org/rfc/rfc9110.html#section-8.3.1), with restrictions described in the README.
See [RFC 6838 section 4.2.8](https://www.rfc-editor.org/rfc/rfc6838.html#section-4.2.8) for structured suffixes.
The build uses a separate checkout of
[Rattle](https://github.com/anthropics/rattle/tree/3237c1496bb7566637d2bacf51c67d8c984d4e56).
