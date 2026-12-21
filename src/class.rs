//! Typed, lazily read views of a class file (`.lvclass`).
//!
//! [`XmlDocument::class`] returns a [`ClassView`] with four groups, mirroring
//! the [`Rsrc::vi`](crate::Rsrc::vi) view of a VI: [`ClassMetadata`],
//! [`ClassHierarchy`], [`ClassMembers`] and [`ClassPrivateData`]. The saved
//! version is resolved once when the view is created; every other structure is
//! read only when a query asks for it, so a malformed optional property does
//! not break unrelated queries. An absent property is `None`; a layout the crate
//! cannot read is an error.

use roxmltree::Node;

use crate::vctp::{read_td_header, read_variable};
use crate::{
    ClassHistory, EncodedProperty, Error, ParentItem, ParentSection, Result, Rsrc, Vctp, Version,
    XmlDocument, XmlKind,
};

const PRIVATE_DATA_PROPERTY: &str = "NI.LVClass.FlattenedPrivateDataCTL";
const TYPE_DEF_CODE: u8 = 0xF1;
const CLUSTER_CODE: u8 = 0x50;

/// A read-only view of a class file.
#[derive(Clone, Copy)]
pub struct ClassView<'d, 'a> {
    document: &'d XmlDocument<'a>,
    version: Version,
}

impl<'a> XmlDocument<'a> {
    /// Creates a typed view of a class file, resolving its saved version once.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` when the document is not a class or its `LVVersion`
    /// attribute is missing or invalid.
    pub fn class(&self) -> Result<ClassView<'_, 'a>> {
        if self.kind() != XmlKind::Class {
            return Err(Error::malformed("document is not a class file"));
        }
        Ok(ClassView {
            document: self,
            version: self.version()?,
        })
    }
}

impl<'d, 'a> ClassView<'d, 'a> {
    /// Returns the saved LabVIEW version resolved when the view was created.
    pub fn version(&self) -> Version {
        self.version
    }

    /// Returns the metadata group.
    pub fn metadata(&self) -> ClassMetadata<'d, 'a> {
        ClassMetadata {
            document: self.document,
        }
    }

    /// Returns the parent and history group.
    pub fn hierarchy(&self) -> ClassHierarchy<'d, 'a> {
        ClassHierarchy {
            document: self.document,
        }
    }

    /// Returns the member list group.
    pub fn members(&self) -> ClassMembers<'d, 'a> {
        ClassMembers {
            document: self.document,
        }
    }

    /// Returns the private data control group.
    pub fn private_data(&self) -> ClassPrivateData<'d, 'a> {
        ClassPrivateData {
            document: self.document,
        }
    }
}

/// Descriptive properties of a class.
#[derive(Clone, Copy)]
pub struct ClassMetadata<'d, 'a> {
    document: &'d XmlDocument<'a>,
}

impl ClassMetadata<'_, '_> {
    /// Reads the owner description, when present.
    pub fn description(&self) -> Result<Option<String>> {
        self.document.description()
    }

    /// Reads `NI.LV.All.SourceOnly`, when present.
    pub fn source_only(&self) -> Result<Option<bool>> {
        self.document.source_only()
    }

    /// Reads `NI.Lib.Version`, the class version text such as `1.0.0.2`.
    pub fn class_version(&self) -> Result<Option<String>> {
        string_property(self.document.root(), "NI.Lib.Version", "Str")
    }

    /// Reads `NI.LVClass.LowestCompatibleVersion`, when present.
    pub fn lowest_compatible_version(&self) -> Result<Option<String>> {
        string_property(
            self.document.root(),
            "NI.LVClass.LowestCompatibleVersion",
            "Str",
        )
    }

    /// Reads `NI.LVClass.IsTransferClass`, when present.
    pub fn is_transfer_class(&self) -> Result<Option<bool>> {
        bool_property(self.document.root(), "NI.LVClass.IsTransferClass")
    }

    /// Reads `NI.LVClass.ClassNameVisibleInProbe`, when present.
    pub fn name_visible_in_probe(&self) -> Result<Option<bool>> {
        bool_property(self.document.root(), "NI.LVClass.ClassNameVisibleInProbe")
    }
}

/// Parent classes and the mutation history.
#[derive(Clone, Copy)]
pub struct ClassHierarchy<'d, 'a> {
    document: &'d XmlDocument<'a>,
}

impl ClassHierarchy<'_, '_> {
    /// Lists the `Parent` items: the parent class and every implemented
    /// interface, as written by LabVIEW 20.0 and later.
    pub fn parent_items(&self) -> Vec<ParentItem> {
        self.document.parent_items()
    }

    /// Reads the class's current parent from its mutation history, or `None`
    /// when the class has no history. `LabVIEW Object` names the root.
    pub fn current_parent(&self) -> Result<Option<ParentSection>> {
        self.document.current_parent()
    }

    /// Decodes the full mutation history, or `None` when there is none.
    ///
    /// Fails with `Unsupported` for classes whose fields are not plain
    /// scalars; [`ClassHierarchy::current_parent`] still works for those.
    pub fn history(&self) -> Result<Option<ClassHistory>> {
        self.document.class_history()
    }
}

/// The items a class lists.
#[derive(Clone, Copy)]
pub struct ClassMembers<'d, 'a> {
    document: &'d XmlDocument<'a>,
}

/// One member item of a class.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassMember {
    /// The item `Name`.
    pub name: String,
    /// The item `Type`, such as `VI` or `Class Private Data`.
    pub item_type: String,
    /// The item `URL`, resolved against the class file.
    pub url: Option<String>,
    /// `NI.ClassItem.MethodScope`: 1 public, 2 private, 3 protected.
    pub scope: Option<u32>,
    /// `NI.ClassItem.IsStaticMethod`. Absent does not mean static: LabVIEW's
    /// accessor wizard omits it for dynamic-dispatch members.
    pub is_static_method: Option<bool>,
}

impl ClassMembers<'_, '_> {
    /// Lists the member VIs and the private data control, in file order.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` when a member's scope or static flag property has a
    /// value of the wrong type.
    pub fn items(&self) -> Result<Vec<ClassMember>> {
        self.document
            .root()
            .descendants()
            .filter(|node| {
                node.has_tag_name("Item")
                    && matches!(node.attribute("Type"), Some("VI" | "Class Private Data"))
            })
            .map(|node| {
                let scope = string_property(node, "NI.ClassItem.MethodScope", "UInt")?
                    .map(|text| {
                        text.trim()
                            .parse::<u32>()
                            .map_err(|_| Error::malformed("invalid NI.ClassItem.MethodScope"))
                    })
                    .transpose()?;
                Ok(ClassMember {
                    name: node.attribute("Name").unwrap_or_default().to_owned(),
                    item_type: node.attribute("Type").unwrap_or_default().to_owned(),
                    url: node.attribute("URL").map(str::to_owned),
                    scope,
                    is_static_method: bool_property(node, "NI.ClassItem.IsStaticMethod")?,
                })
            })
            .collect()
    }
}

/// The class private data control stored in the class file.
#[derive(Clone, Copy)]
pub struct ClassPrivateData<'d, 'a> {
    document: &'d XmlDocument<'a>,
}

/// One field of the private data cluster.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassField {
    /// The field label bytes, empty when the descriptor has none.
    pub label: Vec<u8>,
    /// The field's type descriptor code, such as `0x0A` for a double.
    pub type_code: u8,
}

impl ClassPrivateData<'_, '_> {
    /// Returns the bytes of the embedded control file (an `RSRC` container),
    /// or `None` when the class stores none. Parse them with [`Rsrc::parse`].
    pub fn control_bytes(&self) -> Result<Option<Vec<u8>>> {
        let Some(decoded) = self.document.encoded_property(PRIVATE_DATA_PROPERTY)? else {
            return Ok(None);
        };
        Ok(Some(EncodedProperty::parse(&decoded)?.payload().to_vec()))
    }

    /// Lists the cluster's fields by descending through the class type
    /// definition: the wrapper is a type definition whose qualified name holds a
    /// `.lvclass` file (after any owning libraries), and its child is the
    /// cluster of fields.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` for an unreadable control and `Unsupported` when the
    /// type pool holds no class type definition around a cluster.
    pub fn fields(&self) -> Result<Option<Vec<ClassField>>> {
        let Some(bytes) = self.control_bytes()? else {
            return Ok(None);
        };
        let rsrc = Rsrc::parse(&bytes)?;
        let vctp = rsrc
            .vctp()?
            .ok_or_else(|| Error::unsupported("private data control has no type pool"))?;
        class_fields(&vctp).map(Some)
    }
}

fn class_fields(vctp: &Vctp) -> Result<Vec<ClassField>> {
    let raw = vctp.raw();
    for offset in vctp.flat_offsets() {
        let mut cursor = *offset;
        let (code, _, _) = read_td_header(raw, &mut cursor)?;
        if code != TYPE_DEF_CODE {
            continue;
        }
        // flag word, then the qualified name: u32 part count and Pascal strings
        let mut at = cursor + 4;
        let parts = read_u32(raw, at)?;
        at += 4;
        let mut names_a_class = false;
        for _ in 0..parts {
            let name_len = usize::from(*raw.get(at).ok_or_else(truncated)?);
            let name = raw.get(at + 1..at + 1 + name_len).ok_or_else(truncated)?;
            names_a_class |= name.ends_with(b".lvclass");
            at += 1 + name_len;
        }
        if !names_a_class {
            continue;
        }
        let mut nested = at;
        let (inner_code, _, _) = read_td_header(raw, &mut nested)?;
        if inner_code != CLUSTER_CODE {
            continue;
        }
        let count = read_variable(raw, &mut nested)?;
        let mut fields = Vec::with_capacity(count.min(1024));
        for _ in 0..count {
            let index = read_variable(raw, &mut nested)?;
            let start = *vctp
                .flat_offsets()
                .get(index)
                .ok_or_else(|| Error::malformed("cluster child index is outside the type pool"))?;
            let mut child = start;
            let (type_code, flags, child_len) = read_td_header(raw, &mut child)?;
            let descriptor = raw.get(start..start + child_len).ok_or_else(truncated)?;
            fields.push(ClassField {
                label: if flags & 0x40 != 0 {
                    trailing_label(descriptor)
                } else {
                    Vec::new()
                },
                type_code,
            });
        }
        return Ok(fields);
    }
    Err(Error::unsupported(
        "type pool holds no class type definition around a cluster",
    ))
}

/// The Pascal string that ends a labelled descriptor, found by scanning back
/// from the end (one trailing pad byte allowed), as the default-data reader does.
fn trailing_label(descriptor: &[u8]) -> Vec<u8> {
    for start in (4..descriptor.len()).rev() {
        let length = usize::from(descriptor[start]);
        let end = start + 1 + length;
        let ends_here =
            end == descriptor.len() || (end + 1 == descriptor.len() && descriptor[end] == 0);
        if length > 0 && ends_here && descriptor[start + 1..end].iter().all(|byte| *byte >= 0x20) {
            return descriptor[start + 1..end].to_vec();
        }
    }
    Vec::new()
}

fn truncated() -> Error {
    Error::malformed("type descriptor is truncated")
}

fn read_u32(bytes: &[u8], at: usize) -> Result<usize> {
    let word = bytes.get(at..at + 4).ok_or_else(truncated)?;
    usize::try_from(u32::from_be_bytes(word.try_into().expect("four bytes")))
        .map_err(|_| Error::limit("count exceeds platform limit"))
}

/// Reads a direct child `Property` of `node` with the given name and type.
fn string_property(node: Node<'_, '_>, name: &str, expected_type: &str) -> Result<Option<String>> {
    let mut found = None;
    for property in node
        .children()
        .filter(|child| child.has_tag_name("Property") && child.attribute("Name") == Some(name))
    {
        if found.is_some() {
            return Err(Error::malformed(format!("duplicate {name} property")));
        }
        if property.attribute("Type") != Some(expected_type) {
            return Err(Error::malformed(format!(
                "{name} must be a {expected_type} property"
            )));
        }
        found = Some(
            property
                .children()
                .filter_map(|child| child.text().filter(|_| child.is_text()))
                .collect::<String>(),
        );
    }
    Ok(found)
}

fn bool_property(node: Node<'_, '_>, name: &str) -> Result<Option<bool>> {
    string_property(node, name, "Bool")?
        .map(|text| match text.trim() {
            "true" => Ok(true),
            "false" => Ok(false),
            _ => Err(Error::malformed(format!("{name} must be true or false"))),
        })
        .transpose()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{FileType, RsrcBuilder, encode_flattened_text, encode_zlib};

    const XML: &str = r#"<LVClass LVVersion="24008000">
        <Property Name="NI.Lib.Version" Type="Str">1.0.0.2</Property>
        <Property Name="NI.LVClass.IsTransferClass" Type="Bool">false</Property>
        <Property Name="NI.LV.All.SourceOnly" Type="Bool">true</Property>
        <Item Name="Parent Libraries" Type="Parent Libraries">
            <Item Name="Base.lvclass" Type="Parent" URL="../Base/Base.lvclass"/>
        </Item>
        <Item Name="C.ctl" Type="Class Private Data" URL="C.ctl"/>
        <Item Name="Get.vi" Type="VI" URL="../Get.vi">
            <Property Name="NI.ClassItem.MethodScope" Type="UInt">1</Property>
            <Property Name="NI.ClassItem.IsStaticMethod" Type="Bool">false</Property>
        </Item>
        <Item Name="Set.vi" Type="VI" URL="../Set.vi"/>
    </LVClass>"#;

    fn td(code: u8, flags: u8, body: &[u8]) -> Vec<u8> {
        let length = u16::try_from(4 + body.len()).unwrap();
        let mut out = length.to_be_bytes().to_vec();
        out.extend_from_slice(&[flags, code]);
        out.extend_from_slice(body);
        out
    }

    fn pascal(text: &str) -> Vec<u8> {
        let mut out = vec![u8::try_from(text.len()).unwrap()];
        out.extend_from_slice(text.as_bytes());
        out
    }

    /// A control whose type pool is a class type definition around a cluster
    /// with a labelled double and an unlabelled boolean.
    fn control() -> Vec<u8> {
        let mut double = pascal("Gain");
        double.push(0);
        let mut type_def = 0u32.to_be_bytes().to_vec();
        type_def.extend_from_slice(&2u32.to_be_bytes());
        type_def.extend(pascal("C.lvclass"));
        type_def.extend(pascal("C.ctl"));
        type_def.extend(td(CLUSTER_CODE, 0, &[0, 2, 0, 0, 0, 1]));
        let descriptors = [
            td(0x0A, 0x40, &double),
            td(0x21, 0, &[]),
            td(TYPE_DEF_CODE, 0, &type_def),
        ];
        let mut vctp = 3u32.to_be_bytes().to_vec();
        for descriptor in &descriptors {
            vctp.extend_from_slice(descriptor);
        }
        vctp.extend_from_slice(&[0, 1, 0, 2]);
        RsrcBuilder::new(FileType::Control)
            .add_section(*b"VCTP", 0, encode_zlib(&vctp).unwrap())
            .build()
            .unwrap()
    }

    fn class_xml() -> String {
        let header = [0u8; crate::ENCODED_HEADER_LEN];
        let property = encode_flattened_text(&EncodedProperty::wrap(&header, &control()).unwrap());
        let property = property
            .replace('&', "&amp;")
            .replace('<', "&lt;")
            .replace('>', "&gt;");
        XML.replace(
            "<Item Name=\"C.ctl\"",
            &format!(
                "<Property Name=\"{PRIVATE_DATA_PROPERTY}\" Type=\"Bin\">{property}</Property><Item Name=\"C.ctl\""
            ),
        )
    }

    #[test]
    fn exposes_metadata_hierarchy_and_members() {
        let xml = class_xml();
        let document = XmlDocument::parse(xml.as_bytes(), XmlKind::Class).unwrap();
        let class = document.class().unwrap();
        assert_eq!(class.version().major, 24);
        let metadata = class.metadata();
        assert_eq!(
            metadata.class_version().unwrap().as_deref(),
            Some("1.0.0.2")
        );
        assert_eq!(metadata.is_transfer_class().unwrap(), Some(false));
        assert_eq!(metadata.source_only().unwrap(), Some(true));
        assert_eq!(metadata.lowest_compatible_version().unwrap(), None);

        let hierarchy = class.hierarchy();
        assert_eq!(hierarchy.parent_items().len(), 1);
        assert_eq!(hierarchy.parent_items()[0].name, "Base.lvclass");
        assert_eq!(hierarchy.current_parent().unwrap(), None);

        let members = class.members().items().unwrap();
        assert_eq!(members.len(), 3);
        assert_eq!(members[1].scope, Some(1));
        assert_eq!(members[1].is_static_method, Some(false));
        assert_eq!(members[2].is_static_method, None);
    }

    #[test]
    fn lists_private_data_fields_through_the_type_definition() {
        let xml = class_xml();
        let document = XmlDocument::parse(xml.as_bytes(), XmlKind::Class).unwrap();
        let fields = document
            .class()
            .unwrap()
            .private_data()
            .fields()
            .unwrap()
            .unwrap();
        assert_eq!(
            fields,
            [
                ClassField {
                    label: b"Gain".to_vec(),
                    type_code: 0x0A
                },
                ClassField {
                    label: Vec::new(),
                    type_code: 0x21
                }
            ]
        );
        let without = XmlDocument::parse(XML.as_bytes(), XmlKind::Class).unwrap();
        assert_eq!(
            without.class().unwrap().private_data().fields().unwrap(),
            None
        );
    }

    #[test]
    fn rejects_other_kinds_and_wrongly_typed_properties() {
        let library =
            XmlDocument::parse(br#"<Library LVVersion="24008000"/>"#, XmlKind::Library).unwrap();
        assert!(library.class().is_err());
        let bad = XmlDocument::parse(
            br#"<LVClass LVVersion="24008000"><Property Name="NI.Lib.Version" Type="Int">1</Property></LVClass>"#,
            XmlKind::Class,
        )
        .unwrap();
        let class = bad.class().unwrap();
        assert!(class.metadata().class_version().is_err());
        assert_eq!(class.metadata().is_transfer_class().unwrap(), None);
    }
}
