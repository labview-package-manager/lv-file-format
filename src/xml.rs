//! Format-level reader for LabVIEW XML project, library, and class files.

use crate::{Error, Result, Version};

/// The LabVIEW XML container kind represented by the document root element.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum XmlKind {
    Project,
    Library,
    Class,
}

impl XmlKind {
    /// Maps a LabVIEW XML file extension (without leading dot) to its container kind.
    pub fn from_extension(extension: &str) -> Option<Self> {
        if extension.eq_ignore_ascii_case("lvproj") {
            Some(Self::Project)
        } else if extension.eq_ignore_ascii_case("lvlib") {
            Some(Self::Library)
        } else if extension.eq_ignore_ascii_case("lvclass") {
            Some(Self::Class)
        } else {
            None
        }
    }

    /// Returns the expected XML root element tag name for this container kind.
    pub fn root_tag(self) -> &'static str {
        match self {
            Self::Project => "Project",
            Self::Library => "Library",
            Self::Class => "LVClass",
        }
    }

    /// Returns the owner description property name for this container kind.
    pub fn description_property(self) -> &'static str {
        match self {
            Self::Project => "NI.Project.Description",
            Self::Library | Self::Class => "NI.Lib.Description",
        }
    }
}

/// Size in bytes of the fixed header of an encoded `Bin` property: the saved
/// version word followed by 25 constant bytes.
pub const ENCODED_HEADER_LEN: usize = 29;

/// Decodes LabVIEW's six-bit text encoding used by `Bin` properties and the
/// payload of `NI.LVClass.Geneology`.
///
/// Each character carries six bits, most significant first, as the character
/// code minus `0x21`. Whitespace is ignored and the final group's padding bits
/// are dropped. The text must already be XML-unescaped, as an XML parser
/// returns it.
///
/// # Errors
///
/// Returns `Malformed` for a character outside `!` to `` ` ``.
pub fn decode_flattened_text(text: &str) -> Result<Vec<u8>> {
    let mut out = Vec::with_capacity(text.len() * 6 / 8);
    let (mut accumulator, mut held) = (0u32, 0u32);
    for ch in text.chars().filter(|ch| !ch.is_whitespace()) {
        let value = u32::from(ch)
            .checked_sub(0x21)
            .filter(|value| *value < 64)
            .ok_or_else(|| Error::malformed("invalid character in six-bit encoded text"))?;
        accumulator = (accumulator << 6) | value;
        held += 6;
        if held >= 8 {
            held -= 8;
            out.push((accumulator >> held) as u8);
            accumulator &= (1 << held) - 1;
        }
    }
    Ok(out)
}

/// Encodes bytes as LabVIEW's six-bit text on one line, padding the last group
/// with zero bits. The result is not XML-escaped.
pub fn encode_flattened_text(bytes: &[u8]) -> String {
    let mut out = String::with_capacity(bytes.len() * 8 / 6 + 1);
    let (mut accumulator, mut held) = (0u32, 0u32);
    for byte in bytes {
        accumulator = (accumulator << 8) | u32::from(*byte);
        held += 8;
        while held >= 6 {
            held -= 6;
            out.push(char::from(0x21 + ((accumulator >> held) & 0x3F) as u8));
            accumulator &= (1 << held) - 1;
        }
    }
    if held > 0 {
        out.push(char::from(
            0x21 + ((accumulator << (6 - held)) & 0x3F) as u8,
        ));
    }
    out
}

/// The envelope around the bytes of a decoded `Bin` property.
///
/// The layout is a 29-byte header (the saved version word, then 25 bytes whose
/// meaning is not established), a big-endian `u32` payload length, the payload
/// and four zero bytes. The payload depends on the property: a whole `RSRC`
/// control for `NI.LVClass.FlattenedPrivateDataCTL`, a type descriptor pool for
/// `NI.ClassItem.ConnectorPane`, and a length plus zlib images for `NI.Lib.Icon`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct EncodedProperty<'a> {
    header: &'a [u8],
    payload: &'a [u8],
}

impl<'a> EncodedProperty<'a> {
    /// Splits decoded property bytes into header and payload.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` when the bytes are shorter than the header and
    /// length, when the payload overruns them, or when anything other than four
    /// zero bytes follows it.
    pub fn parse(bytes: &'a [u8]) -> Result<Self> {
        let length_end = ENCODED_HEADER_LEN + 4;
        let length = bytes
            .get(ENCODED_HEADER_LEN..length_end)
            .ok_or_else(|| Error::malformed("encoded property is shorter than its header"))?;
        let length = usize::try_from(u32::from_be_bytes(length.try_into().expect("four bytes")))
            .map_err(|_| Error::limit("encoded property length exceeds platform limit"))?;
        let payload_end = length_end
            .checked_add(length)
            .ok_or_else(|| Error::limit("encoded property length overflows"))?;
        let payload = bytes
            .get(length_end..payload_end)
            .ok_or_else(|| Error::malformed("encoded property payload runs past its bytes"))?;
        if bytes[payload_end..] != [0; 4] {
            return Err(Error::malformed(
                "encoded property must end with four zero bytes",
            ));
        }
        Ok(Self {
            header: &bytes[..ENCODED_HEADER_LEN],
            payload,
        })
    }

    /// Returns the 29-byte header.
    pub fn header(&self) -> &'a [u8] {
        self.header
    }

    /// Returns the version word at the start of the header.
    pub fn version_word(&self) -> u32 {
        u32::from_be_bytes(self.header[..4].try_into().expect("four bytes"))
    }

    /// Returns the payload between the length and the trailer.
    pub fn payload(&self) -> &'a [u8] {
        self.payload
    }

    /// Builds property bytes from a header and a payload.
    pub fn wrap(header: &[u8; ENCODED_HEADER_LEN], payload: &[u8]) -> Result<Vec<u8>> {
        let length = u32::try_from(payload.len())
            .map_err(|_| Error::limit("encoded property payload exceeds u32"))?;
        let mut out = Vec::with_capacity(ENCODED_HEADER_LEN + 8 + payload.len());
        out.extend_from_slice(header);
        out.extend_from_slice(&length.to_be_bytes());
        out.extend_from_slice(payload);
        out.extend_from_slice(&[0; 4]);
        Ok(out)
    }
}

/// A parent class listed by a `Parent` item.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParentItem {
    /// The qualified name, `Library.lvlib:Class.lvclass` or `Class.lvclass`.
    pub name: String,
    /// The `URL`, resolved against the file that holds it.
    pub url: Option<String>,
}

/// A parsed LabVIEW XML container document backed by a borrowed UTF-8 buffer.
pub struct XmlDocument<'a> {
    kind: XmlKind,
    document: roxmltree::Document<'a>,
}

impl<'a> XmlDocument<'a> {
    /// Parses a UTF-8 LabVIEW XML document and verifies its root element tag.
    pub fn parse(bytes: &'a [u8], expected_kind: XmlKind) -> Result<Self> {
        let text = std::str::from_utf8(bytes)
            .map_err(|error| Error::malformed(format!("XML must be UTF-8: {error}")))?;
        let document = roxmltree::Document::parse(text.trim_start_matches('\u{feff}'))
            .map_err(|error| Error::malformed(format!("invalid XML: {error}")))?;
        let expected_root = expected_kind.root_tag();
        if !document.root_element().has_tag_name(expected_root) {
            return Err(Error::malformed(format!(
                "expected XML root {expected_root}"
            )));
        }
        Ok(Self {
            kind: expected_kind,
            document,
        })
    }

    /// Returns the root element for views in this crate.
    pub(crate) fn root(&self) -> roxmltree::Node<'_, 'a> {
        self.document.root_element()
    }

    /// Returns the container kind validated during parsing.
    pub fn kind(&self) -> XmlKind {
        self.kind
    }

    /// Reads the owner's `NI.LV.All.SourceOnly` boolean property, when present.
    pub fn source_only(&self) -> Result<Option<bool>> {
        let root = self.document.root_element();
        let mut value = None;
        for property in root.children().filter(|node| {
            node.has_tag_name("Property") && node.attribute("Name") == Some("NI.LV.All.SourceOnly")
        }) {
            if value.is_some() {
                return Err(Error::malformed("duplicate NI.LV.All.SourceOnly property"));
            }
            if property.attribute("Type") != Some("Bool")
                || property.children().any(|node| node.is_element())
            {
                return Err(Error::malformed(
                    "NI.LV.All.SourceOnly must be a Bool property",
                ));
            }
            let text: String = property
                .children()
                .filter_map(|node| node.text().filter(|_| node.is_text()))
                .collect();
            value = Some(match text.trim() {
                "true" => true,
                "false" => false,
                _ => {
                    return Err(Error::malformed(
                        "NI.LV.All.SourceOnly must be true or false",
                    ));
                }
            });
        }
        Ok(value)
    }

    /// Decodes the root `LVVersion` hexadecimal attribute into a LabVIEW version.
    pub fn version(&self) -> Result<Version> {
        let stamp = self
            .document
            .root_element()
            .attribute("LVVersion")
            .ok_or_else(|| Error::malformed("missing root LVVersion attribute"))?;
        if !(7..=8).contains(&stamp.len()) || !stamp.bytes().all(|b| b.is_ascii_hexdigit()) {
            return Err(Error::malformed("invalid root LVVersion attribute"));
        }
        let word = u32::from_str_radix(stamp, 16)
            .map_err(|_| Error::malformed("invalid root LVVersion attribute"))?;
        Version::from_word(word)
    }

    /// Reads the owner's description property text, when present.
    pub fn description(&self) -> Result<Option<String>> {
        let root = self.document.root_element();
        let property_name = self.kind.description_property();
        let mut value = None;
        for property in root.children().filter(|node| {
            node.has_tag_name("Property") && node.attribute("Name") == Some(property_name)
        }) {
            if value.is_some() {
                return Err(Error::malformed(format!(
                    "duplicate {property_name} property"
                )));
            }
            if property.attribute("Type") != Some("Str")
                || property.children().any(|node| node.is_element())
            {
                return Err(Error::malformed(format!(
                    "{property_name} must be a Str property"
                )));
            }
            let text: String = property
                .children()
                .filter_map(|node| node.text().filter(|_| node.is_text()))
                .collect();
            value = Some(text);
        }
        Ok(value)
    }

    /// Decodes a direct child `Bin` property of the root by name.
    ///
    /// Returns the full decoded bytes, envelope included; pass them to
    /// [`EncodedProperty::parse`]. `None` when the property is absent.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` for a duplicate property, a property that is not
    /// `Bin`, or text outside the six-bit alphabet.
    pub fn encoded_property(&self, name: &str) -> Result<Option<Vec<u8>>> {
        let mut found = None;
        for property in
            self.document.root_element().children().filter(|node| {
                node.has_tag_name("Property") && node.attribute("Name") == Some(name)
            })
        {
            if found.is_some() {
                return Err(Error::malformed(format!("duplicate {name} property")));
            }
            if property.attribute("Type") != Some("Bin") {
                return Err(Error::malformed(format!("{name} must be a Bin property")));
            }
            let text: String = property
                .children()
                .filter_map(|node| node.text().filter(|_| node.is_text()))
                .collect();
            found = Some(decode_flattened_text(&text)?);
        }
        Ok(found)
    }

    /// Decodes the six-bit text inside a class's `NI.LVClass.Geneology` value.
    ///
    /// The result is the unenveloped mutation history: a name count, the class's
    /// qualified name, an empty path, an entry count and one entry per saved
    /// class version, as documented in the atlas. `None` when the class has no
    /// such property or it has no `Val` text.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` for text outside the six-bit alphabet.
    pub fn mutation_history_bytes(&self) -> Result<Option<Vec<u8>>> {
        if self.kind != XmlKind::Class {
            return Ok(None);
        }
        let Some(property) = self.document.root_element().children().find(|node| {
            node.has_tag_name("Property")
                && node.attribute("Name") == Some("NI.LVClass.Geneology")
                && node.attribute("Type") == Some("Xml")
        }) else {
            return Ok(None);
        };
        let Some(value) = property.descendants().find(|node| node.has_tag_name("Val")) else {
            return Ok(None);
        };
        let text: String = value
            .children()
            .filter_map(|node| node.text().filter(|_| node.is_text()))
            .collect();
        if text.trim().is_empty() {
            return Ok(None);
        }
        decode_flattened_text(&text).map(Some)
    }

    /// Decodes a class's mutation history into versions, fields and parents.
    ///
    /// `None` when the class has no history. The current parent is
    /// [`ClassHistory::current_parent`](crate::ClassHistory::current_parent).
    ///
    /// # Errors
    ///
    /// Returns the errors of [`decode_flattened_text`] and
    /// [`ClassHistory::parse`](crate::ClassHistory::parse), including `Unsupported`
    /// for fields that are not plain scalars.
    pub fn class_history(&self) -> Result<Option<crate::ClassHistory>> {
        self.mutation_history_bytes()?
            .map(|bytes| crate::ClassHistory::parse(&bytes))
            .transpose()
    }

    /// Reads the class's current parent from its mutation history.
    ///
    /// Searches back from the end of the history, so it also works for classes
    /// whose fields are not plain scalars. `LabVIEW Object` names the root.
    /// `None` when the class has no history.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` when the history does not end with a parent section.
    pub fn current_parent(&self) -> Result<Option<crate::ParentSection>> {
        self.mutation_history_bytes()?
            .map(|bytes| crate::ClassHistory::last_parent(&bytes))
            .transpose()
    }

    /// Lists the `Parent` items of a class or library: each parent's
    /// qualified name and `URL`.
    ///
    /// LabVIEW 20.0 and later write the direct parents (the parent class and
    /// every implemented interface) here; older classes use an encoded
    /// property or the mutation history instead.
    pub fn parent_items(&self) -> Vec<ParentItem> {
        self.document
            .root_element()
            .descendants()
            .filter(|node| node.has_tag_name("Item") && node.attribute("Type") == Some("Parent"))
            .map(|node| ParentItem {
                name: node.attribute("Name").unwrap_or_default().to_owned(),
                url: node.attribute("URL").map(str::to_owned),
            })
            .collect()
    }

    /// Lists saved `URL` attributes of all `VI` items in the document.
    ///
    /// Unsaved VI items without a `URL` attribute are omitted. An explicitly
    /// empty or whitespace-only `URL` attribute is rejected as malformed.
    pub fn vi_member_urls(&self) -> Result<Vec<String>> {
        let mut members = Vec::new();
        for item in self
            .document
            .root_element()
            .descendants()
            .filter(|node| node.has_tag_name("Item") && node.attribute("Type") == Some("VI"))
        {
            let Some(url) = item.attribute("URL") else {
                continue;
            };
            if url.trim().is_empty() {
                return Err(Error::malformed("library VI item has an empty URL"));
            }
            members.push(url.to_owned());
        }
        Ok(members)
    }

    /// Reports whether a class root has nonempty `NI.LVClass.Geneology` content.
    pub fn has_mutation_history(&self) -> bool {
        if self.kind != XmlKind::Class {
            return false;
        }
        self.document.root_element().children().any(|node| {
            node.has_tag_name("Property")
                && node.attribute("Name") == Some("NI.LVClass.Geneology")
                && node.attribute("Type") == Some("Xml")
                && node.children().any(|child| {
                    child.is_element() || child.text().is_some_and(|text| !text.trim().is_empty())
                })
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_source_only_version_and_description_for_each_kind() {
        let xml = b"\xef\xbb\xbf<?xml version=\"1.0\"?>\
            <Library LVVersion=\"24008000\">\
            <Property Name=\"NI.LV.All.SourceOnly\" Type=\"Bool\"> true </Property>\
            <Property Name=\"NI.Lib.Description\" Type=\"Str\">Shared library.</Property>\
            <Item Name=\"Untitled 8\" Type=\"VI\"/>\
            <Item Name=\"member.vi\" Type=\"VI\" URL=\"../member.vi\"/>\
            </Library>";
        let doc = XmlDocument::parse(xml, XmlKind::Library).unwrap();
        assert_eq!(doc.kind(), XmlKind::Library);
        assert_eq!(doc.source_only().unwrap(), Some(true));
        assert_eq!(doc.version().unwrap().major, 24);
        assert_eq!(
            doc.description().unwrap().as_deref(),
            Some("Shared library.")
        );
        assert_eq!(doc.vi_member_urls().unwrap(), vec!["../member.vi"]);
        assert!(!doc.has_mutation_history());
    }

    #[test]
    fn detects_class_mutation_history_only_on_root_geneology_property() {
        let with_history = XmlDocument::parse(
            br#"<LVClass><Property Name="NI.LVClass.Geneology" Type="Xml"><History/></Property></LVClass>"#,
            XmlKind::Class,
        )
        .unwrap();
        assert!(with_history.has_mutation_history());

        let nested_only = XmlDocument::parse(
            br#"<LVClass><Item><Property Name="NI.LVClass.Geneology" Type="Xml"><History/></Property></Item></LVClass>"#,
            XmlKind::Class,
        )
        .unwrap();
        assert!(!nested_only.has_mutation_history());
    }

    #[test]
    fn six_bit_text_round_trips_and_rejects_foreign_characters() {
        for len in 0..40usize {
            let bytes: Vec<u8> = (0..len).map(|i| (i * 37 + 11) as u8).collect();
            let text = encode_flattened_text(&bytes);
            assert!(text.chars().all(|ch| ('!'..='`').contains(&ch)));
            assert_eq!(decode_flattened_text(&text).unwrap(), bytes);
        }
        assert_eq!(encode_flattened_text(&[0, 0, 0]), "!!!!");
        assert_eq!(decode_flattened_text("!!\n!!").unwrap(), [0, 0, 0]);
        assert!(decode_flattened_text("a").is_err());
        assert!(decode_flattened_text(" ").unwrap().is_empty());
    }

    #[test]
    fn splits_and_rewraps_an_encoded_property_envelope() {
        let mut header = [7u8; ENCODED_HEADER_LEN];
        header[..4].copy_from_slice(&0x2400_8000u32.to_be_bytes());
        let bytes = EncodedProperty::wrap(&header, b"payload").unwrap();
        let parsed = EncodedProperty::parse(&bytes).unwrap();
        assert_eq!(parsed.version_word(), 0x2400_8000);
        assert_eq!(parsed.header(), header);
        assert_eq!(parsed.payload(), b"payload");

        assert!(EncodedProperty::parse(&bytes[..bytes.len() - 1]).is_err());
        let mut bad_trailer = bytes.clone();
        *bad_trailer.last_mut().unwrap() = 1;
        assert!(EncodedProperty::parse(&bad_trailer).is_err());
        assert!(EncodedProperty::parse(&bytes[..20]).is_err());
    }

    #[test]
    fn reads_encoded_properties_and_history_text_from_a_class() {
        let header = [0u8; ENCODED_HEADER_LEN];
        let property = encode_flattened_text(&EncodedProperty::wrap(&header, b"abc").unwrap());
        let history = encode_flattened_text(&[0, 0, 0, 1]);
        let xml = format!(
            r#"<LVClass><Property Name="NI.ClassItem.ConnectorPane" Type="Bin">{property}</Property><Property Name="NI.LVClass.Geneology" Type="Xml"><String><Name></Name><Val>{history}</Val></String></Property></LVClass>"#
        );
        let document = XmlDocument::parse(xml.as_bytes(), XmlKind::Class).unwrap();
        let bytes = document
            .encoded_property("NI.ClassItem.ConnectorPane")
            .unwrap()
            .unwrap();
        assert_eq!(EncodedProperty::parse(&bytes).unwrap().payload(), b"abc");
        assert_eq!(document.encoded_property("missing").unwrap(), None);
        assert_eq!(
            document.mutation_history_bytes().unwrap(),
            Some(vec![0, 0, 0, 1])
        );
        let wrong_type = XmlDocument::parse(
            br#"<LVClass><Property Name="p" Type="Str">x</Property></LVClass>"#,
            XmlKind::Class,
        )
        .unwrap();
        assert!(wrong_type.encoded_property("p").is_err());
    }

    #[test]
    fn rejects_wrong_root_malformed_properties_and_empty_vi_urls() {
        assert!(XmlDocument::parse(b"<Library/>", XmlKind::Project).is_err());

        let dup = XmlDocument::parse(
            br#"<Project><Property Name="NI.LV.All.SourceOnly" Type="Bool">true</Property><Property Name="NI.LV.All.SourceOnly" Type="Bool">false</Property></Project>"#,
            XmlKind::Project,
        )
        .unwrap();
        assert!(dup.source_only().is_err());

        let empty_url = XmlDocument::parse(
            br#"<Library><Item Name="m.vi" Type="VI" URL="  "/></Library>"#,
            XmlKind::Library,
        )
        .unwrap();
        assert_eq!(
            empty_url.vi_member_urls(),
            Err(Error::malformed("library VI item has an empty URL"))
        );
    }
}
