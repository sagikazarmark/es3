# es3

[![crates.io](https://img.shields.io/crates/v/es3?style=flat-square)](https://crates.io/crates/es3)
[![docs.rs](https://img.shields.io/docsrs/es3?style=flat-square)](https://docs.rs/es3)
[![Rust version](https://img.shields.io/crates/msrv/es3?style=flat-square)](https://crates.io/crates/es3)

**Parse ES3 dossiers, extract embedded documents into memory, and check XML signatures in Rust.**

Part of [es3](https://github.com/sagikazarmark/es3). Your application supplies
the XML and decides where to store the extracted bytes.

## Quick start

In a Rust binary project, save the [sample dossier](https://raw.githubusercontent.com/sagikazarmark/es3/main/crates/es3/tests/fixtures/vendor/generated/es3-multi-document-profiles.es3)
as `dossier.es3` next to `Cargo.toml`. Add the library:

```bash
cargo add es3
```

In `src/main.rs`, list the entries that support extraction:

```rust
use es3::Dossier;
use std::fs::File;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dossier = Dossier::from_reader(File::open("dossier.es3")?)?;
    for entry in dossier.documents_iter() {
        if entry.can_extract() {
            println!("{}: {} ({})", entry.index(), entry.title(), entry.mime_type());
        }
    }
    Ok(())
}
```

```bash
cargo run
```

The sample prints three entries, including `1: metadata.json (application/json)`.
Use `dossier.extract_document(1)?` to get that document and read its `bytes`
field. For encrypted entries, `entry.unavailable_reason()` explains why
extraction is unavailable.

`Dossier::from_bytes` and `Dossier::from_reader` accept UTF-8 and declared
ISO-8859-2 inputs up to 64 MiB. `source_xml()` returns UTF-8 text with a
corresponding encoding declaration after conversion. For structural diagnostics
on invalid files, pass the result of `es3::read_dossier_xml(reader)` to
`es3::verify_structure_str`.

Signature comment attachments follow regular documents. `entry.signature_comment()`
reports their owning signature, not its validity. Empty document placeholders
are skipped and reported by `dossier.verify_structure()`. For a nested dossier,
check `entry.is_nested_dossier()` and parse the extracted bytes separately.

## Documentation

- [Read and extract documents](https://docs.rs/es3/latest/es3/struct.Dossier.html)
- [Report structural errors in the original XML](https://docs.rs/es3/latest/es3/fn.verify_structure_str.html)
- [Configure signature scope and trust](https://docs.rs/es3/latest/es3/struct.VerificationOptions.html)

## Security considerations

Parsing does not verify signatures. On native targets, `Dossier::verify` with
`VerificationOptions::default()` checks dossier-level signatures. Use
`with_signature_scope(SignatureScope::All)` to include embedded documents.
On `wasm32`, use `verify_structure_str` for structural checks; cryptographic
XML signature verification is unavailable.

`VerificationReport::checked_layers_ok()` accepts unchecked layers. If you
require a trusted signature, supply a pinned certificate or trust anchor from
an independent source and require `Passed` for both `validation.cryptographic`
and `validation.trust`. Revocation and timestamp validity are not checked.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
