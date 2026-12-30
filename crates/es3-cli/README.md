# es3-cli

[![crates.io](https://img.shields.io/crates/v/es3-cli?style=flat-square)](https://crates.io/crates/es3-cli)
[![Rust version](https://img.shields.io/crates/msrv/es3-cli?style=flat-square)](https://crates.io/crates/es3-cli)

**List and extract documents from ES3 dossiers and verify signatures from the command line.**

Part of [es3](https://github.com/sagikazarmark/es3). The `es3-cli` package
installs the `es3` executable.

## Quick start

Save the [sample dossier](https://raw.githubusercontent.com/sagikazarmark/es3/main/crates/es3/tests/fixtures/vendor/generated/es3-multi-document-profiles.es3)
as `dossier.es3`. Install the command with Cargo and inspect the file:

```bash
cargo install es3-cli --locked
es3 list dossier.es3
```

The listing shows three documents. Check the `EXTRACTION` column before
selecting a document by its zero-based index or unique, exact title:

```bash
es3 extract dossier.es3 --output selected --index 0
es3 extract dossier.es3 --output selected --title "metadata.json"
```

Each command prints the path it wrote. To extract all documents into a new
directory, omit the selector:

```bash
es3 extract dossier.es3 --output all-documents
```

Batch extraction fails if any document is encrypted. Use a selector to
extract an unencrypted entry instead. Existing files are protected unless
you pass `--overwrite`.

The `ORIGIN` column identifies documents attached to a signature comment
as `signature[N].comment` (zero-based signature position in the XML).
These entries follow the main documents and are included in batch extraction.
`list --json` includes `signature_comment` only on attachments. To see warnings
about skipped empty document placeholders, run `verify --structure-only`.

## Verification

`es3 verify` checks the structure and looks for signatures on both the
dossier and its documents. Use `--structure-only` to skip signature checks.
For scripts, `list` and `verify` both support JSON:

```bash
es3 list dossier.es3 --json
es3 verify dossier.es3 --json
```

The sample is unsigned. Its `validation.structural` result is `Passed`, while
`validation.cryptographic` and `validation.trust` are `NotChecked`.

## Security considerations

A successful exit means the checks that ran passed. If you require a trusted
signer, supply an independently obtained certificate with `--pinned-cert`
or a trust anchor with `--trusted-anchor`. Check that both the signature
and trust results are `Passed`. Verification does not check revocation or
timestamp validity.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
