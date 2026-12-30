# openSzigno interoperability fixtures

Unmodified synthetic test data from [Watt-Mind/openSzigno, revision
288996af](https://github.com/Watt-Mind/openSzigno/tree/288996af15c6f1d6a76b75a4ef98d2d956ee2167/tests/fixtures)
under [CC0-1.0](LICENSE). No vendor files, personal data or production keys.
See [the upstream OpenSSL vector notes](https://github.com/Watt-Mind/openSzigno/blob/288996af15c6f1d6a76b75a4ef98d2d956ee2167/tests/fixtures/xmldsig/README.md)
for the synthetic certificate and signature provenance.

| Fixture | Expected in es3 |
|---|---|
| `created.es3`, `create/*.txt` | Extract both original names and bytes. |
| `receipt-comment.es3` | Extract the acknowledgement and signature comment. The signature is a placeholder. |
| `compatible-namespace.es3` | Keep `ruling.txt`, warn about the empty placeholder. |
| `duplicate-id.es3`, `unresolved-objref.es3` | Fail structural validation. |
| `nested-dossier.es3` | Extract the inner dossier as one file. |
| `xmldsig/openssl-rsa-sha256.es3`, `xmldsig/root.pem` | Verify signature value, reject reference scope under the ES3 policy. Use this test anchor only with this vector. |
