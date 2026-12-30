use es3::{Dossier, verify_structure_str};

const CREATED: &str = include_str!("fixtures/openszigno/created.es3");
const RECEIPT: &str = include_str!("fixtures/openszigno/receipt-comment.es3");
const PLACEHOLDER: &str = include_str!("fixtures/openszigno/compatible-namespace.es3");

#[test]
fn original_names_and_contents_survive_extraction() {
    let dossier = CREATED.parse::<Dossier>().unwrap();
    for (name, bytes) in [
        (
            "hello.txt",
            include_bytes!("fixtures/openszigno/create/hello.txt").as_slice(),
        ),
        (
            "note.txt",
            include_bytes!("fixtures/openszigno/create/note.txt").as_slice(),
        ),
    ] {
        let extracted = dossier.extract_document_by_title(name).unwrap();
        assert_eq!(extracted.filename, name);
        assert_eq!(extracted.bytes, bytes);
    }
}

#[test]
fn receipt_comment_is_an_attachment_with_a_signature_owner() {
    let dossier = RECEIPT.parse::<Dossier>().unwrap();
    let entries = dossier.documents();
    assert_eq!(entries.len(), 2);
    assert!(entries[0].signature_comment().is_none());
    assert_eq!(entries[0].suggested_filename(), "acknowledgement.xml");
    let origin = entries[1].signature_comment().unwrap();
    assert_eq!(origin.signature_index, 0);
    assert_eq!(origin.signature_id.as_deref(), Some("Signature1"));
    let comment = dossier.extract_document(1).unwrap();
    assert_eq!(comment.filename, "Synthetic check result.txt");
    assert_eq!(
        comment.bytes,
        b"Synthetic receipt result. Not a real court document.\n"
    );
    assert_eq!(dossier.verify_structure().document_signature_count, 1);
    assert_eq!(dossier.verify_structure(), verify_structure_str(RECEIPT));

    let unrelated = RECEIPT.replace("es:Comment", "es:Metadata");
    assert_eq!(unrelated.parse::<Dossier>().unwrap().documents().len(), 1);
}

#[test]
fn skip_only_an_empty_object_and_keep_contiguous_indices() {
    let empty = "<ec:Document><ds:Object/></ec:Document>";
    let xml = PLACEHOLDER.replace(
        "<ec:Documents Id=\"Documents1\">",
        &format!("<ec:Documents Id=\"Documents1\">{empty}"),
    );
    let dossier = xml.parse::<Dossier>().unwrap();
    let report = dossier.verify_structure();
    assert_eq!(report, verify_structure_str(&xml));
    assert_eq!(report.document_count, 1);
    assert_eq!(
        report
            .warnings
            .iter()
            .filter(|w| w.message.contains("placeholder"))
            .count(),
        2
    );
    assert!(
        report
            .warnings
            .iter()
            .any(|w| w.message.contains("SignatureProfile OBJREF"))
    );
    assert_eq!(dossier.extract_document(0).unwrap().filename, "ruling.txt");
    for other in [
        "<ds:Object>QQ==</ds:Object>",
        "<ds:Object/><ds:Signature/>",
        "<ds:Object><ec:Title/></ds:Object>",
        "<ds:Object/><ds:Object/>",
    ] {
        let invalid = PLACEHOLDER.replace("<ds:Object/>", other);
        assert!(invalid.parse::<Dossier>().is_err(), "{other}");
    }
}

#[test]
fn profile_references_are_optional_but_must_match_their_own_content() {
    for (xml, reason) in [
        (
            include_str!("fixtures/openszigno/duplicate-id.es3"),
            "duplicate XML Id",
        ),
        (
            include_str!("fixtures/openszigno/unresolved-objref.es3"),
            "DossierProfile OBJREF",
        ),
        (
            &CREATED.replace("OBJREF=\"obj0\"", "OBJREF=\"#obj1\""),
            "DocumentProfile OBJREF",
        ),
        (
            &RECEIPT.replace("OBJREF=\"CommentObject1\"", "OBJREF=\"DocumentObject1\""),
            "DocumentProfile OBJREF",
        ),
    ] {
        let report = verify_structure_str(xml);
        assert!(report.errors[0].message.contains(reason), "{report:?}");
        assert!(xml.parse::<Dossier>().is_err());
    }
    let optional = CREATED
        .replace(" OBJREF=\"documents\"", "")
        .replace(" OBJREF=\"obj0\"", "");
    assert!(verify_structure_str(&optional).is_ok());
}

#[test]
fn nested_dossier_is_a_separately_readable_payload() {
    let outer = include_str!("fixtures/openszigno/nested-dossier.es3")
        .parse::<Dossier>()
        .unwrap();
    let file = outer.extract_document(0).unwrap();
    assert!(file.entry.is_nested_dossier());
    assert_eq!(file.filename, "court.dosszie");
    let inner = Dossier::from_bytes(&file.bytes).unwrap();
    assert_eq!(inner.extract_document(0).unwrap().filename, "inner.txt");
}

#[test]
fn iso_8859_2_is_selected_by_xml_declaration_only() {
    let xml = CREATED.replace("hello.txt", "Árvíztűrő.TXT");
    let utf8 = Dossier::from_bytes(xml.as_bytes()).unwrap();
    let latin = xml.replace("encoding=\"UTF-8\"", "encoding = 'iso-8859-2'");
    let (encoded, _, errors) = encoding_rs::ISO_8859_2.encode(&latin);
    assert!(!errors);
    let dossier = Dossier::from_reader(encoded.as_ref()).unwrap();
    assert_eq!(dossier.documents(), utf8.documents());
    assert_eq!(
        dossier.extract_document(0).unwrap().filename,
        "Árvíztűrő.TXT"
    );
    assert_eq!(
        dossier.extract_document(0).unwrap(),
        utf8.extract_document(0).unwrap()
    );
    assert_eq!(
        Dossier::from_bytes(dossier.source_xml().as_bytes())
            .unwrap()
            .documents(),
        utf8.documents()
    );

    let unsupported = CREATED.replace("UTF-8", "windows-1250");
    assert!(matches!(
        Dossier::from_bytes(unsupported.as_bytes()),
        Err(es3::Error::UnsupportedEncoding)
    ));
    let mislabeled = xml.replace("extension=\"txt\"", "charset=\"ISO-8859-2\"");
    let (invalid, _, _) = encoding_rs::ISO_8859_2.encode(&mislabeled);
    assert!(matches!(
        Dossier::from_bytes(&invalid),
        Err(es3::Error::Utf8(_))
    ));
}

#[cfg(not(target_arch = "wasm32"))]
#[test]
fn openssl_vector_distinguishes_signature_value_from_es3_policy() {
    use es3::{SignatureFindingKind, SignatureScope, VerificationOptions};
    let options = VerificationOptions::default()
        .with_signature_scope(SignatureScope::Document)
        .with_trusted_anchor_certificate(
            include_bytes!("fixtures/openszigno/xmldsig/root.pem").as_slice(),
        );
    let report = es3::verify_str(
        include_str!("fixtures/openszigno/xmldsig/openssl-rsa-sha256.es3"),
        options,
    );
    assert!(!report.checked_layers_ok());
    let signatures = report.signatures.unwrap();
    assert!(signatures.signatures[0].signature_value_valid);
    assert!(signatures.errors.iter().any(|error| error.kind
        == SignatureFindingKind::VerificationPolicyDenied
        && error.message.contains("#sigprof0")));
}
