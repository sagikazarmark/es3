use std::borrow::Cow;
use std::io::Read;

use roxmltree::Node;

use crate::{Error, Result};

pub(crate) const DS_NS: &str = "http://www.w3.org/2000/09/xmldsig#";
pub(crate) const XML_PARSE_NODE_LIMIT: u32 = 4_096;
const XML_PARSE_MARKER_LIMIT: usize = XML_PARSE_NODE_LIMIT as usize;

/// Maximum encoded dossier size for byte and reader inputs (64 MiB).
pub const MAX_INPUT_SIZE: usize = 64 * 1024 * 1024;

/// Read a bounded ES3 input for `verify_str` or `verify_structure_str`.
pub fn read_dossier_xml(reader: impl Read) -> Result<String> {
    let mut bytes = Vec::new();
    reader
        .take(MAX_INPUT_SIZE as u64 + 1)
        .read_to_end(&mut bytes)
        .map_err(|source| Error::ReadInput { source })?;
    decode_xml(Cow::Owned(bytes)).map(Cow::into_owned)
}

pub(crate) fn decode_xml(bytes: Cow<'_, [u8]>) -> Result<Cow<'_, str>> {
    if bytes.len() > MAX_INPUT_SIZE {
        return Err(Error::InputTooLarge {
            limit: MAX_INPUT_SIZE,
        });
    }
    let content = bytes.strip_prefix(b"\xef\xbb\xbf").unwrap_or(&bytes);
    if let Some((offset, label)) = declared_encoding(content) {
        if label.eq_ignore_ascii_case("ISO-8859-2") || label.eq_ignore_ascii_case("ISO_8859-2") {
            // The declaration is ASCII. Update it so source_xml() can be read
            // back as UTF-8 without decoding the document a second time.
            let (text, _) = encoding_rs::ISO_8859_2.decode_without_bom_handling(content);
            let mut xml = text.into_owned();
            xml.replace_range(offset..offset + label.len(), "UTF-8");
            return Ok(Cow::Owned(xml));
        }
        if !label.eq_ignore_ascii_case("UTF-8") && !label.eq_ignore_ascii_case("UTF8") {
            return Err(Error::UnsupportedEncoding);
        }
    }
    match bytes {
        Cow::Borrowed(bytes) => Ok(Cow::Borrowed(std::str::from_utf8(bytes)?)),
        Cow::Owned(bytes) => String::from_utf8(bytes)
            .map(Cow::Owned)
            .map_err(|error| Error::Utf8(error.utf8_error())),
    }
}

// Inspect only quoted pseudo-attributes of the leading XML declaration.
// In particular, a MIME charset or a processing instruction is not an encoding.
fn declared_encoding(bytes: &[u8]) -> Option<(usize, &str)> {
    let rest = bytes.strip_prefix(b"<?xml")?;
    if !rest.first()?.is_ascii_whitespace() {
        return None;
    }
    let end = bytes.windows(2).position(|pair| pair == b"?>")?;
    let declaration = &bytes[b"<?xml".len()..end];
    if !declaration.is_ascii() {
        return None;
    }
    let mut attrs = std::str::from_utf8(declaration).ok()?;
    while !attrs.is_empty() {
        let (key, rest) = attrs.trim_start().split_once('=')?;
        let rest = rest.trim_start();
        let quote = rest.chars().next().filter(|c| matches!(c, '\'' | '"'))?;
        let (value, tail) = rest[1..].split_once(quote)?;
        if key.trim_end() == "encoding" {
            let value_start = end - rest.len() + 1;
            return Some((value_start, value));
        }
        attrs = tail;
    }
    None
}

pub(crate) fn parse_xml_document(xml: &str) -> Result<roxmltree::Document<'_>> {
    ensure_xml_marker_budget(xml.as_bytes())?;
    roxmltree::Document::parse_with_options(
        xml,
        roxmltree::ParsingOptions {
            allow_dtd: false,
            nodes_limit: XML_PARSE_NODE_LIMIT,
            entity_resolver: None,
        },
    )
    .map_err(Error::Xml)
}

fn ensure_xml_marker_budget(xml: &[u8]) -> Result<()> {
    let attribute_markers = xml.iter().filter(|byte| **byte == b'=').count();
    if attribute_markers > XML_PARSE_MARKER_LIMIT {
        return Err(Error::XmlAttributeMarkerLimitReached {
            markers: attribute_markers,
            limit: XML_PARSE_MARKER_LIMIT,
        });
    }
    Ok(())
}

pub(crate) fn is_es(node: Node<'_, '_>, name: &str) -> bool {
    node.is_element()
        && node.tag_name().name() == name
        && node.tag_name().namespace().is_some()
        && node.tag_name().namespace() != Some(DS_NS)
}

pub(crate) fn is_ds(node: Node<'_, '_>, name: &str) -> bool {
    node.is_element()
        && node.tag_name().name() == name
        && node.tag_name().namespace() == Some(DS_NS)
}

pub(crate) fn child_es<'a, 'input>(node: Node<'a, 'input>, name: &str) -> Option<Node<'a, 'input>> {
    let namespace = node.tag_name().namespace();
    node.children()
        .find(|child| is_es_child(*child, name, namespace))
}

pub(crate) fn children_es<'a, 'input>(
    node: Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    let namespace = node.tag_name().namespace();
    node.children()
        .filter(move |child| is_es_child(*child, name, namespace))
}

pub(crate) fn children_ds<'a, 'input>(
    node: Node<'a, 'input>,
    name: &'static str,
) -> impl Iterator<Item = Node<'a, 'input>> {
    node.children().filter(move |child| is_ds(*child, name))
}

pub(crate) fn child_text(node: Node<'_, '_>, name: &str) -> Option<String> {
    child_es(node, name).map(|child| child.text().unwrap_or_default().to_owned())
}

pub(crate) fn document_profile_path(index: usize, suffix: &str) -> String {
    format!("Document[{index}]/{suffix}")
}

fn is_es_child(node: Node<'_, '_>, name: &str, namespace: Option<&str>) -> bool {
    node.is_element() && node.tag_name().name() == name && node.tag_name().namespace() == namespace
}
