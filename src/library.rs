//! Typed, lazily read views of a library file (`.lvlib`).
//!
//! [`XmlDocument::library`] returns a [`LibraryView`] with a metadata group and
//! a members group, mirroring [`XmlDocument::class`]. The saved version is
//! resolved once; everything else is read when asked for. Scope handling
//! follows labview-mcp's census of libraries, see the XML atlas.

use roxmltree::Node;

use crate::{Error, Result, Version, XmlDocument, XmlKind};

const SCOPE_PROPERTY: &str = "NI.LibItem.Scope";

/// A read-only view of a library file.
#[derive(Clone, Copy)]
pub struct LibraryView<'d, 'a> {
    document: &'d XmlDocument<'a>,
    version: Version,
}

impl<'a> XmlDocument<'a> {
    /// Creates a typed view of a library file, resolving its saved version once.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` when the document is not a library or its `LVVersion`
    /// attribute is missing or invalid.
    pub fn library(&self) -> Result<LibraryView<'_, 'a>> {
        if self.kind() != XmlKind::Library {
            return Err(Error::malformed("document is not a library file"));
        }
        Ok(LibraryView {
            document: self,
            version: self.version()?,
        })
    }
}

impl<'d, 'a> LibraryView<'d, 'a> {
    /// Returns the saved LabVIEW version resolved when the view was created.
    pub fn version(&self) -> Version {
        self.version
    }

    /// Returns the metadata group.
    pub fn metadata(&self) -> LibraryMetadata<'d, 'a> {
        LibraryMetadata {
            document: self.document,
        }
    }

    /// Returns the member list group.
    pub fn members(&self) -> LibraryMembers<'d, 'a> {
        LibraryMembers {
            document: self.document,
        }
    }
}

/// Descriptive properties of a library.
#[derive(Clone, Copy)]
pub struct LibraryMetadata<'d, 'a> {
    document: &'d XmlDocument<'a>,
}

impl LibraryMetadata<'_, '_> {
    /// Reads the owner description, when present (usually absent).
    pub fn description(&self) -> Result<Option<String>> {
        self.document.description()
    }

    /// Reads `NI.LV.All.SourceOnly`, when present.
    pub fn source_only(&self) -> Result<Option<bool>> {
        self.document.source_only()
    }

    /// Reads `NI.Lib.Version`, the library version text such as `1.0.0.0`.
    pub fn library_version(&self) -> Result<Option<String>> {
        text_property(self.document.root(), "NI.Lib.Version", "Str")
    }

    /// Reads `NI.Lib.SourceVersion`, the saved version in decimal. LabVIEW
    /// writes it only when it saves in its own version.
    pub fn source_version(&self) -> Result<Option<i64>> {
        text_property(self.document.root(), "NI.Lib.SourceVersion", "Int")?
            .map(|text| {
                text.trim()
                    .parse()
                    .map_err(|_| Error::malformed("invalid NI.Lib.SourceVersion"))
            })
            .transpose()
    }

    /// Reads `NI.Lib.HelpPath`, when present.
    pub fn help_path(&self) -> Result<Option<String>> {
        text_property(self.document.root(), "NI.Lib.HelpPath", "Str")
    }

    /// Reads `NI.Lib.Locked`, when present.
    pub fn locked(&self) -> Result<Option<bool>> {
        match text_property(self.document.root(), "NI.Lib.Locked", "Bool")?.as_deref() {
            None => Ok(None),
            Some("true") => Ok(Some(true)),
            Some("false") => Ok(Some(false)),
            Some(_) => Err(Error::malformed("NI.Lib.Locked must be true or false")),
        }
    }

    /// Reads `NI.Lib.ContainingLib`, the library that contains this one.
    pub fn containing_library(&self) -> Result<Option<String>> {
        text_property(self.document.root(), "NI.Lib.ContainingLib", "Str")
    }
}

/// Access scope of a library item, from `NI.LibItem.Scope`.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum AccessScope {
    /// Value 1; also the default at the library root.
    Public,
    /// Value 2.
    Private,
    /// Value 3, used by classes; none was found in LabVIEW 2026 libraries.
    Protected,
    /// Value 4: only friends can call. labview-mcp's own summary still lists it
    /// as unestablished; a later section corrects it to Community.
    Community,
    /// Any other stored value.
    Other(i64),
}

impl AccessScope {
    fn from_value(value: i64) -> Self {
        match value {
            1 => Self::Public,
            2 => Self::Private,
            3 => Self::Protected,
            4 => Self::Community,
            other => Self::Other(other),
        }
    }
}

/// What a library item is, from its `Type` attribute.
#[derive(Clone, Debug, Eq, PartialEq)]
pub enum LibraryItemKind {
    /// A `.vi`, `.vim` or `.ctl` file; split them by extension.
    Vi,
    /// A virtual folder, which carries scope for the items beneath it.
    Folder,
    /// A class nested in the library.
    Class,
    /// A non-VI file owned by the library.
    Document,
    /// Any other `Type`, such as `Variable`, kept as written.
    Other(String),
}

/// One member item of a library, with the folders above it.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct LibraryItem {
    /// The item `Name`.
    pub name: String,
    /// The item kind.
    pub kind: LibraryItemKind,
    /// The item `URL`, resolved against the library file.
    pub url: Option<String>,
    /// Names of the enclosing folders, outermost first.
    pub folders: Vec<String>,
    /// The item's own `NI.LibItem.Scope`, when it carries one.
    pub scope: Option<AccessScope>,
    /// The item's own scope, else the nearest enclosing folder's, else public.
    ///
    /// Which of the two wins when both exist is not measured: labview-mcp found
    /// no item with its own scope inside a scoped folder. Never read a folder's
    /// name as its scope.
    pub effective_scope: AccessScope,
}

/// A friend recorded in the library's Friends List.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Friend {
    /// `true` for a `Friended VI`, `false` for a `Friended Library`.
    pub is_vi: bool,
    /// The qualified name of the friend.
    pub name: String,
    /// The friend's `URL`.
    pub url: Option<String>,
}

/// The items a library lists.
#[derive(Clone, Copy)]
pub struct LibraryMembers<'d, 'a> {
    document: &'d XmlDocument<'a>,
}

impl LibraryMembers<'_, '_> {
    /// Lists every item below the root in file order, folders included, with
    /// folder scope propagated. The Friends List is reported by
    /// [`LibraryMembers::friends`] instead.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` when a scope property is not an integer.
    pub fn items(&self) -> Result<Vec<LibraryItem>> {
        let mut out = Vec::new();
        collect_items(self.document.root(), &mut Vec::new(), None, &mut out)?;
        Ok(out)
    }

    /// Lists the friends of the library, in file order.
    pub fn friends(&self) -> Vec<Friend> {
        self.document
            .root()
            .children()
            .filter(|node| {
                node.has_tag_name("Item") && node.attribute("Type") == Some("Friends List")
            })
            .flat_map(|list| list.children().filter(Node::is_element))
            .filter_map(|node| {
                let is_vi = match node.attribute("Type") {
                    Some("Friended VI") => true,
                    Some("Friended Library") => false,
                    _ => return None,
                };
                Some(Friend {
                    is_vi,
                    name: node.attribute("Name").unwrap_or_default().to_owned(),
                    url: node.attribute("URL").map(str::to_owned),
                })
            })
            .collect()
    }

    /// Lists the `URL` of every `VI` item, as [`XmlDocument::vi_member_urls`].
    pub fn vi_urls(&self) -> Result<Vec<String>> {
        self.document.vi_member_urls()
    }
}

fn collect_items(
    parent: Node<'_, '_>,
    folders: &mut Vec<String>,
    folder_scope: Option<AccessScope>,
    out: &mut Vec<LibraryItem>,
) -> Result<()> {
    for node in parent
        .children()
        .filter(|node| node.has_tag_name("Item") && node.attribute("Type") != Some("Friends List"))
    {
        let kind = match node.attribute("Type") {
            Some("VI") => LibraryItemKind::Vi,
            Some("Folder") => LibraryItemKind::Folder,
            Some("LVClass") => LibraryItemKind::Class,
            Some("Document") => LibraryItemKind::Document,
            other => LibraryItemKind::Other(other.unwrap_or_default().to_owned()),
        };
        let scope = text_property(node, SCOPE_PROPERTY, "Int")?
            .map(|text| {
                text.trim()
                    .parse::<i64>()
                    .map(AccessScope::from_value)
                    .map_err(|_| Error::malformed("invalid NI.LibItem.Scope"))
            })
            .transpose()?;
        let name = node.attribute("Name").unwrap_or_default().to_owned();
        out.push(LibraryItem {
            name: name.clone(),
            kind: kind.clone(),
            url: node.attribute("URL").map(str::to_owned),
            folders: folders.clone(),
            scope,
            effective_scope: scope.or(folder_scope).unwrap_or(AccessScope::Public),
        });
        if kind == LibraryItemKind::Folder {
            folders.push(name);
            collect_items(node, folders, scope.or(folder_scope), out)?;
            folders.pop();
        }
    }
    Ok(())
}

fn text_property(node: Node<'_, '_>, name: &str, expected_type: &str) -> Result<Option<String>> {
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

#[cfg(test)]
mod tests {
    use super::*;

    const XML: &str = r#"<Library LVVersion="24008000">
        <Property Name="NI.Lib.Version" Type="Str">1.0.0.3</Property>
        <Property Name="NI.Lib.SourceVersion" Type="Int">604012544</Property>
        <Property Name="NI.Lib.Locked" Type="Bool">false</Property>
        <Item Name="Friends List" Type="Friends List">
            <Item Name="Other.lvlib" Type="Friended Library" URL="../Other.lvlib"/>
            <Item Name="Other.lvlib:Go.vi" Type="Friended VI" URL="../Go.vi"/>
        </Item>
        <Item Name="Public API" Type="Folder">
            <Property Name="NI.LibItem.Scope" Type="Int">1</Property>
            <Item Name="Open.vi" Type="VI" URL="Open.vi"/>
            <Item Name="Inner" Type="Folder">
                <Item Name="Deep.vi" Type="VI" URL="Deep.vi"/>
            </Item>
        </Item>
        <Item Name="Private" Type="Folder">
            <Property Name="NI.LibItem.Scope" Type="Int">2</Property>
            <Item Name="Hidden.vi" Type="VI" URL="Hidden.vi">
                <Property Name="NI.LibItem.Scope" Type="Int">4</Property>
            </Item>
        </Item>
        <Item Name="Root.vi" Type="VI" URL="Root.vi"/>
        <Item Name="Shared" Type="Variable"/>
    </Library>"#;

    #[test]
    fn lists_items_with_folder_scope_and_friends() {
        let document = XmlDocument::parse(XML.as_bytes(), XmlKind::Library).unwrap();
        let library = document.library().unwrap();
        let members = library.members();
        let items = members.items().unwrap();
        let find = |name: &str| items.iter().find(|item| item.name == name).unwrap();

        assert_eq!(find("Open.vi").effective_scope, AccessScope::Public);
        assert_eq!(find("Open.vi").folders, ["Public API"]);
        assert_eq!(find("Deep.vi").folders, ["Public API", "Inner"]);
        assert_eq!(find("Deep.vi").scope, None);
        assert_eq!(find("Deep.vi").effective_scope, AccessScope::Public);
        assert_eq!(find("Hidden.vi").scope, Some(AccessScope::Community));
        assert_eq!(find("Hidden.vi").effective_scope, AccessScope::Community);
        assert_eq!(find("Root.vi").effective_scope, AccessScope::Public);
        assert_eq!(find("Private").kind, LibraryItemKind::Folder);
        assert_eq!(
            find("Shared").kind,
            LibraryItemKind::Other("Variable".into())
        );
        assert!(items.iter().all(|item| item.name != "Friends List"));

        let friends = members.friends();
        assert_eq!(friends.len(), 2);
        assert!(!friends[0].is_vi);
        assert!(friends[1].is_vi);
        assert_eq!(friends[1].name, "Other.lvlib:Go.vi");
    }

    #[test]
    fn inherits_a_private_folder_scope_and_reads_metadata() {
        let xml = XML.replace(
            r#"<Property Name="NI.LibItem.Scope" Type="Int">4</Property>"#,
            "",
        );
        let document = XmlDocument::parse(xml.as_bytes(), XmlKind::Library).unwrap();
        let library = document.library().unwrap();
        let items = library.members().items().unwrap();
        let hidden = items.iter().find(|item| item.name == "Hidden.vi").unwrap();
        assert_eq!(hidden.effective_scope, AccessScope::Private);
        assert_eq!(library.version().major, 24);
        let metadata = library.metadata();
        assert_eq!(
            metadata.library_version().unwrap().as_deref(),
            Some("1.0.0.3")
        );
        assert_eq!(metadata.source_version().unwrap(), Some(604_012_544));
        assert_eq!(metadata.locked().unwrap(), Some(false));
        assert_eq!(metadata.help_path().unwrap(), None);
    }

    #[test]
    fn rejects_other_kinds_and_bad_scope_values() {
        let class =
            XmlDocument::parse(br#"<LVClass LVVersion="24008000"/>"#, XmlKind::Class).unwrap();
        assert!(class.library().is_err());
        let bad = XmlDocument::parse(
            br#"<Library LVVersion="24008000"><Item Name="a.vi" Type="VI"><Property Name="NI.LibItem.Scope" Type="Int">x</Property></Item></Library>"#,
            XmlKind::Library,
        )
        .unwrap();
        assert!(bad.library().unwrap().members().items().is_err());
    }
}
