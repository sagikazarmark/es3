# What es3 could adopt from openSzigno

Source comparison: [Watt-Mind/openSzigno `develop` at `288996af`][upstream]
and local `es3` at `4b3f96c` **before the compatibility changes**. See the
[interoperability tests](../../crates/es3/tests/openszigno.rs) for current
behavior. The proposals below follow the [ES3 domain
boundaries](../../CONTEXT.md); they are not roadmap commitments.

## Start with interoperability tests

Run a small selection of the [synthetic fixtures][fixtures] through es3 in CI.
Record the upstream revision, provenance, expected result and license as in
our [fixture manifest](../../crates/es3/tests/fixtures/vendor/manifest.tsv).
Keep these separate from vendor samples: they test another implementation's
choices, not Microsec output. The fixtures are [dedicated under CC0][cc0].

I ran the local `es3 list --json` and `es3 verify --structure-only --json`
on all 14 `.es3` files under upstream `tests/fixtures`, plus targeted
extraction and verification runs. Upstream expectations below come from
its code and tests, not a second CLI run.

| Input | Observed in es3 | Recommended behavior |
|---|---|---|
| `created.es3` | Both files match `create/` byte for byte, but their names are `hello.txt.txt` and `note.txt.txt`. Our [quick start](../../README.md#command-line) also produces `metadata.json.json`. | In [shared filename generation](../../crates/es3/src/output.rs#L7-L22), [compare the suffix case-insensitively][names] before appending. Test collisions after normalization. |
| `receipt-comment.es3` | List and extract find the acknowledgement only. The second document is attached to a signature. | Parse `SignatureProfile/Comment/Document` [with its owning signature][comments], as permitted by the [schema][xsd] and [v1.5][spec] p. 15. Append after normal entries to preserve indices; expose origin, not an assertion of verification. |
| `compatible-namespace.es3` | The [profile count check](../../crates/es3/src/parsed.rs#L128-L151) rejects the second document, hiding `ruling.txt` from `list`. | [v1.5][spec] §5 allows a document containing **only one empty `ds:Object`**. Skip that placeholder with a warning. [Upstream skips any profile-less document][placeholders]; keep the exception narrow. |
| `duplicate-id.es3`, `unresolved-objref.es3` | Both pass structural verification without warnings. | Check unique IDs and resolve supplied profile references to the correct [dossier][dossier-ref] or [document][document-ref] content. Support `Id` and `#Id` spellings. Unlike upstream, keep `OBJREF` optional per [v1.5][spec] pp. 8–9. |
| `nested-dossier.es3` | The extracted dossier opens in a second `list` run and contains `inner.txt`. | Mark nested dossiers in the inventory first. Make automatic expansion opt-in with shared depth and byte limits. |

**Encoding:** Re-encoding `plain-base64.es3` as declared ISO-8859-2 with the
title `Árvíztűrő.txt` caused `list` to exit 2 at the UTF-8 read. [IANA][iana]
lists both encodings. Follow the [encoding tests][encoding] and decode XML
bytes centrally in [es3](../../crates/es3/src/dossier.rs#L22-L34), including
input from the [CLI](../../crates/es3-cli/src/main.rs#L249-L255) and
[browser](../../crates/es3-web/src/app.rs#L304). Test equivalent titles and
identical extracted bytes for both encodings.

**Signature policy:** With `xmldsig/openssl-rsa-sha256.es3` and its synthetic
`--trusted-anchor .../xmldsig/root.pem`, es3 reported `signature_value_valid:
true`, trust `Passed`, but cryptographic `Failed` (`VerificationPolicyDenied`).
The vector references the enclosing `ds:Object` (`#sigobj0`), whereas
[es3 expects](../../crates/es3/src/verify.rs#L805-L869) the profile itself
(`#sigprof0`). [Upstream accepts both][scope] and [expects an indeterminate
overall verdict][vector]. [v1.5][spec] §3.2.1.3.1 names the profile explicitly.
Keep this as a test distinguishing signature math from ES3 policy; do not
relax the rule based on this vector alone.

## CLI and library design

### Separate command completion from the verification result

openSzigno writes a [versioned JSON response][response] with `command`,
`ok`, `data` and coded notices for [completed runs and failures][dispatch],
including [usage errors][usage]. Its [unsigned dossier test][unsigned]
illustrates the distinction: `ok: true`, `data.verdict: "indeterminate"`,
`no_signatures`, [exit 7][exit].

The [es3 CLI](../../crates/es3-cli/src/main.rs#L103-L247) emits an array for
`list --json`, a report for `verify --json`, paths for `extract`, and text
on stderr for read errors. A [failed structural check](../../crates/es3-cli/tests/cli.rs#L315-L336)
already returns a JSON report with exit 1.

**Proposal:** Offer an opt-in versioned format across all three commands.
Keep existing `--json` shapes. Return one object on stdout with `completed`,
command-specific data and stable error codes. Test stdout, stderr and exit
status together for a failed check, a missing file and invalid arguments.

### Explain which checks the caller required

openSzigno [records policy and limits alongside checks][policy]. Its
[verdict rules][checks] distinguish failed checks from unknown or skipped
checks; informational findings do not lower the verdict.

In es3, [disabled checks and no matching signatures](../../crates/es3/src/verify.rs#L475-L498)
both yield `None`. [The resulting layers](../../crates/es3/src/dossier.rs#L90-L119)
can be `NotChecked` and still [pass `checked_layers_ok()`](../../crates/es3/tests/verify.rs#L415-L435).
Scope matters: the [library defaults to dossier signatures](../../crates/es3/src/verify.rs#L334-L343),
the [CLI to all signatures](../../crates/es3-cli/src/main.rs#L73-L81).

**Proposal:** Report the selected scope, trust inputs by kind and reasons
for `NotChecked`. Keep the current default. An opt-in signature requirement
could reject an empty selection without calling a signature invalid. A trusted
signer requirement should demand both cryptographic and trust `Passed` under
an [explicit pin or anchor](../../crates/es3-cli/README.md#L54-L60).

### Budget input and batch output separately

openSzigno [reads at most the input cap plus one byte][reader]. Its
[limits][limits] distinguish per-document decoding from the batch total:
the [CLI planner][plan] adds actual decoded lengths with checked arithmetic
before retaining each result. This bounds planned output, not peak memory.

es3 already limits [XML complexity](../../crates/es3/src/xml.rs#L5-L30)
and [ZIP expansion](../../crates/es3/src/transform.rs#L251-L273), but the
[CLI](../../crates/es3-cli/src/main.rs#L249-L259) and
[`from_reader`](../../crates/es3/src/dossier.rs#L22-L34) buffer the entire input.

**Proposal:** Add bounded reads and share a decoded-byte budget across
[CLI extraction](../../crates/es3-cli/src/main.rs#L173-L198) and
[web downloads](../../crates/es3-web/src/session.rs#L65-L90). Keep per-document
limits active during [structural inspection](../../crates/es3/src/transform.rs#L146-L178):
it can expand ZIP data before extraction starts.

### Plan output names before writing

openSzigno [checks planned names against existing outputs][preflight], then
[creates files exclusively and tracks them for best-effort rollback][writer].
The [es3 CLI writer](../../crates/es3-cli/src/main.rs#L268-L327) chooses names
as it writes, so a conflict on the second file can leave the first behind.

**Proposal:** In default no-overwrite mode, preflight the complete name list,
retain [exclusive creation](../../crates/es3-cli/src/main.rs#L363-L380), and
report any incomplete cleanup. Keep rollback limited to new files: replacing
an existing file with [`--overwrite`](../../crates/es3-cli/src/main.rs#L382-L435)
is atomic per file, not across the batch.

[upstream]: https://github.com/Watt-Mind/openSzigno/tree/288996af15c6f1d6a76b75a4ef98d2d956ee2167
[fixtures]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/tests/fixtures/README.md
[cc0]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/tests/fixtures/LICENSE
[names]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/src/extract/names.rs#L131-L153
[comments]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-core/src/parse.rs#L117-L188
[placeholders]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-core/src/parse.rs#L59-L72
[dossier-ref]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-core/src/parse.rs#L31-L44
[document-ref]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-core/src/parse.rs#L197-L234
[encoding]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-core/tests/encoding.rs#L16-L66
[scope]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-verify/src/scope.rs#L162-L179
[vector]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-verify/tests/vectors.rs#L265-L299
[spec]: https://static.e-szigno.hu/e-akta/e-akta_specifikacio_v1.5.pdf
[xsd]: https://www.microsec.hu/ds/e-szigno30.xsd
[iana]: https://www.iana.org/assignments/media-types/application/vnd.eszigno3+xml
[response]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/src/response.rs#L12-L36
[dispatch]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/src/main.rs#L135-L194
[usage]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/src/main.rs#L218-L249
[unsigned]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/tests/verify.rs#L163-L185
[exit]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/src/commands/verify.rs#L366-L395
[policy]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-verify/src/lib.rs#L512-L542
[checks]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-verify/src/codes.rs#L324-L339
[reader]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/src/input.rs#L128-L152
[limits]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-core/src/model.rs#L5-L38
[plan]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/src/extract/plan.rs#L103-L160
[preflight]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/src/commands/extract.rs#L80-L122
[writer]: https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/crates/openszigno-cli/src/extract/write.rs#L24-L103
