# es3

[![CI](https://img.shields.io/github/actions/workflow/status/sagikazarmark/es3/ci.yaml?style=flat-square&label=CI)](https://github.com/sagikazarmark/es3/actions/workflows/ci.yaml)
[![OpenSSF Scorecard](https://api.securityscorecards.dev/projects/github.com/sagikazarmark/es3/badge?style=flat-square)](https://securityscorecards.dev/viewer/?uri=github.com/sagikazarmark/es3)
[![crates.io](https://img.shields.io/crates/v/es3?style=flat-square)](https://crates.io/crates/es3)
[![docs.rs](https://img.shields.io/docsrs/es3?style=flat-square)](https://docs.rs/es3)
[![Rust version](https://img.shields.io/crates/msrv/es3?style=flat-square)](https://crates.io/crates/es3)

**Inspect ES3 dossiers, extract embedded documents, and verify XML signatures.**

An ES3 dossier is an XML file that bundles documents with metadata, signatures,
and timestamps. Use the `es3` command to work with files, or integrate the
Rust library into your application. The browser app lets you inspect and
download documents locally. Signature verification requires a native build.

[Web app source](crates/es3-web/) · [CLI guide](crates/es3-cli/) · [API reference](https://docs.rs/es3)

## Features

- 📋 **Document inventory** — See titles, MIME types, sizes, and extraction availability before writing files.
- 📎 **Signature attachments** — Find and extract documents attached to signature comments, including receipt results.
- 📂 **Selective extraction** — Retrieve a document by index or exact title, or unpack a whole dossier.
- 🧾 **Structured reports** — Read findings in the terminal or use JSON in scripts.
- 🔏 **Signature verification** — Check XML signatures on the dossier, its documents, or both.
- 🔐 **Signer trust** — Pin a signer certificate or supply a trust anchor for offline checks.

## Crates

| Crate | Description | Version | Documentation |
|---|---|---|---|
| [`es3`](crates/es3/) | Parse, extract, and verify dossiers in Rust | [![crates.io](https://img.shields.io/crates/v/es3?style=flat-square)](https://crates.io/crates/es3) | [![docs.rs](https://img.shields.io/docsrs/es3?style=flat-square)](https://docs.rs/es3) |
| [`es3-cli`](crates/es3-cli/) | Install the `es3` command | [![crates.io](https://img.shields.io/crates/v/es3-cli?style=flat-square)](https://crates.io/crates/es3-cli) | [CLI guide](crates/es3-cli/README.md) |

## Quick start

Use Rust 1.92 or later with Cargo. Save the [sample dossier](https://raw.githubusercontent.com/sagikazarmark/es3/main/crates/es3/tests/fixtures/vendor/generated/es3-multi-document-profiles.es3)
as `dossier.es3` in your working directory.

### Command line

Install the CLI and list the embedded documents:

```bash
cargo install es3-cli --locked
es3 list dossier.es3
```

The sample lists three documents. Extract the second one using its zero-based
index:

```bash
es3 extract dossier.es3 --output extracted --index 1
```

The command prints the path of the file it wrote. Open it to see `{"ok":true}`.
See the [CLI guide](crates/es3-cli/README.md) for extraction by title, batch
extraction, and verification.

### Rust library

In a Rust binary project, add the library:

```bash
cargo add es3
```

Put `dossier.es3` next to `Cargo.toml` and read the same document into memory
in `src/main.rs`:

```rust
use es3::Dossier;
use std::fs::File;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dossier = Dossier::from_reader(File::open("dossier.es3")?)?;
    let document = dossier.extract_document_by_title("metadata.json")?;
    print!("{}", std::str::from_utf8(&document.bytes)?);
    Ok(())
}
```

Run the program to print `{"ok":true}`:

```bash
cargo run
```

For dossiers with unknown titles, [list the entries first](crates/es3/README.md#quick-start).

## Examples

Run the [Dioxus web app](crates/es3-web/) from the repository root with
[devenv](https://devenv.sh/):

```bash
devenv up web:serve
```

Open the address printed by the server (port `8080` by default). Choose
`dossier.es3` to inspect the entries and download individual documents.
To serve a static copy instead, run `nix build .#web` and serve `result/public/`.

## Security considerations

Listing or extracting documents does not verify signatures. To check a signed
dossier and its embedded documents, run:

```bash
es3 verify dossier.es3 --json
```

Inspect `validation` in the report. For the unsigned sample, `structural` is
`Passed` but `cryptographic` and `trust` are `NotChecked`. Signer trust requires a
certificate you supply independently via `--pinned-cert` or `--trusted-anchor`.
Verification does not establish revocation status, timestamp validity, or legal
validity.

## Limitations

Byte and file inputs support UTF-8 and XML-declared ISO-8859-2 up to 64 MiB.
The parser limits each encoded payload to 16 MiB and combined decoded content
to 512 MiB. Embedded dossiers are extracted as files; open them separately to
inspect their contents.

You can extract Base64 payloads, including single-file ZIP archives. Encrypted
documents appear in the listing but cannot be decrypted. In a mixed dossier,
select an unencrypted document by index or title.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <https://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <https://opensource.org/licenses/MIT>)

at your option.

### Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted
for inclusion in the work by you, as defined in the Apache-2.0 license, shall be
dual licensed as above, without any additional terms or conditions.
