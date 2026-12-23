//! Typed, lazy read-only view of a palette menu resource (`.mnu`, file type `LMNU`).
//!
//! [`Rsrc::menu`] returns a [`MenuView`] over the item list (`CPST`) and the
//! container paths (`LPTH`). A menu has no `LVSR` save record, so unlike
//! [`Vi`](crate::Vi) it carries no LabVIEW version.
//!
//! Sections are addressed by their section index. What the indices of one file
//! select is not established; see the research register. Every other block of a
//! menu is left unread.

use crate::{Error, FileType, Pth, Reader, Result, Rsrc};

/// Upper bound on counted records, so a corrupt count cannot force a large allocation.
const MAX_RECORDS: usize = 1 << 16;

/// A read-only view of a palette menu resource.
#[derive(Clone, Copy)]
pub struct MenuView<'r, 'a> {
    rsrc: &'r Rsrc<'a>,
}

impl<'a> Rsrc<'a> {
    /// Creates a typed view of a palette menu resource.
    ///
    /// # Errors
    ///
    /// Returns `Unsupported` when the resource is not a menu (`LMNU`).
    pub fn menu(&self) -> Result<MenuView<'_, 'a>> {
        if self.file_type() != FileType::Menu {
            return Err(Error::unsupported(
                "menu query view requires a menu resource",
            ));
        }
        Ok(MenuView { rsrc: self })
    }
}

impl<'r, 'a> MenuView<'r, 'a> {
    /// Lists the section indices of the `CPST` and `LPTH` blocks, ascending, without duplicates.
    ///
    /// The meaning of an index is not established.
    pub fn indices(&self) -> Vec<u32> {
        let mut indices: Vec<u32> = self
            .rsrc
            .blocks()
            .filter(|block| matches!(&block.ident(), b"CPST" | b"LPTH"))
            .flat_map(|block| block.sections().map(|section| section.index()))
            .collect();
        indices.sort_unstable();
        indices.dedup();
        indices
    }

    /// Reads the `CPST` item names of the section at `index`, in stored order.
    ///
    /// The record is a u32 count followed by that many one-byte-length strings
    /// (pylabview's `CPST` string list). Names are file names such as a VI or a
    /// submenu; no further interpretation is made, and empty names are kept.
    /// Returns `Ok(None)` when no `CPST` section has this index.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` when the block occurs twice, the record is
    /// truncated or has bytes after the counted items, and `Limit` when the
    /// count is implausible.
    pub fn items(&self, index: u32) -> Result<Option<Vec<&'a [u8]>>> {
        let Some(section) = self.rsrc.section(b"CPST", index)? else {
            return Ok(None);
        };
        let mut reader = Reader::new(section.raw_data());
        let count = reader.count(MAX_RECORDS)?;
        let mut items = Vec::with_capacity(count);
        for _ in 0..count {
            items.push(reader.pascal_u8()?);
        }
        finish(&reader, "CPST")?;
        Ok(Some(items))
    }

    /// Reads the `LPTH` paths of the section at `index`, in stored order.
    ///
    /// The record is a u32 count followed by that many flattened paths.
    /// labview-mcp reports that they name the containers (directory, library
    /// or class) in which items are looked up. The record does not say which
    /// items use which path. Returns `Ok(None)` when no `LPTH` section has
    /// this index.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` or `Unsupported` for a duplicate block, a bad count,
    /// a path that does not parse, or bytes after the counted paths.
    pub fn paths(&self, index: u32) -> Result<Option<Vec<Pth>>> {
        let Some(section) = self.rsrc.section(b"LPTH", index)? else {
            return Ok(None);
        };
        let bytes = section.raw_data();
        let mut reader = Reader::new(bytes);
        let count = reader.count(MAX_RECORDS)?;
        let mut paths = Vec::with_capacity(count);
        for _ in 0..count {
            let (path, consumed) = Pth::parse_prefix(&bytes[reader.position()..])?;
            reader.take(consumed)?;
            paths.push(path);
        }
        finish(&reader, "LPTH")?;
        Ok(Some(paths))
    }
}

/// Rejects bytes left after the last counted record.
fn finish(reader: &Reader<'_>, block: &'static str) -> Result<()> {
    if reader.remaining() != 0 {
        return Err(Error::malformed(format!(
            "{block} has bytes after its last record"
        )));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RsrcBuilder;

    const INDEX: u32 = u32::MAX;

    fn pascal_list(items: &[&str]) -> Vec<u8> {
        let mut bytes = (items.len() as u32).to_be_bytes().to_vec();
        for item in items {
            bytes.push(item.len() as u8);
            bytes.extend_from_slice(item.as_bytes());
        }
        bytes
    }

    fn path(components: &[&str]) -> Vec<u8> {
        let body: usize = 4 + components.iter().map(|part| 1 + part.len()).sum::<usize>();
        let mut bytes = b"PTH0".to_vec();
        bytes.extend_from_slice(&(body as u32).to_be_bytes());
        bytes.extend_from_slice(&0u16.to_be_bytes());
        bytes.extend_from_slice(&(components.len() as u16).to_be_bytes());
        for part in components {
            bytes.push(part.len() as u8);
            bytes.extend_from_slice(part.as_bytes());
        }
        bytes
    }

    fn menu_bytes(items: Vec<u8>) -> Vec<u8> {
        let mut paths = 2u32.to_be_bytes().to_vec();
        paths.extend(path(&["<vilib>", "Lib"]));
        paths.extend(path(&["<menus>", "Categories", "m.lvlib"]));
        RsrcBuilder::new(FileType::Menu)
            .add_section(*b"CPST", INDEX, items)
            .add_section(*b"LPTH", INDEX, paths)
            .build()
            .unwrap()
    }

    #[test]
    fn reads_items_and_paths() {
        let bytes = menu_bytes(pascal_list(&["Close.vi", "", "sub.mnu"]));
        let rsrc = Rsrc::parse(&bytes).unwrap();
        let menu = rsrc.menu().unwrap();
        assert_eq!(menu.indices(), [INDEX]);
        assert_eq!(
            menu.items(INDEX).unwrap().unwrap(),
            [b"Close.vi".as_slice(), b"", b"sub.mnu"]
        );
        let paths = menu.paths(INDEX).unwrap().unwrap();
        assert_eq!(paths.len(), 2);
        assert_eq!(paths[0].symbolic_root(), Some(b"<vilib>".as_slice()));
        assert_eq!(paths[1].components[2], b"m.lvlib");
        assert!(menu.items(0).unwrap().is_none());
        assert!(menu.paths(0).unwrap().is_none());
    }

    #[test]
    fn indices_are_sorted_and_sections_are_addressed_independently() {
        let bytes = RsrcBuilder::new(FileType::Menu)
            .add_section(*b"CPST", u32::MAX, pascal_list(&["a.vi"]))
            .add_section(*b"CPST", u32::MAX - 2, pascal_list(&["b.vi"]))
            .build()
            .unwrap();
        let rsrc = Rsrc::parse(&bytes).unwrap();
        let menu = rsrc.menu().unwrap();
        assert_eq!(menu.indices(), [u32::MAX - 2, u32::MAX]);
        assert_eq!(
            menu.items(u32::MAX - 2).unwrap().unwrap(),
            [b"b.vi".as_slice()]
        );
        assert!(menu.paths(u32::MAX).unwrap().is_none());
    }

    #[test]
    fn menu_view_requires_a_menu_resource() {
        let bytes = RsrcBuilder::new(FileType::Control)
            .add_section(*b"CPST", INDEX, pascal_list(&[]))
            .build()
            .unwrap();
        assert!(matches!(
            Rsrc::parse(&bytes).unwrap().menu(),
            Err(Error::Unsupported(_))
        ));
        let menu = menu_bytes(pascal_list(&[]));
        let rsrc = Rsrc::parse(&menu).unwrap();
        assert_eq!(rsrc.file_type(), FileType::Menu);
        assert!(!rsrc.is_vi());
    }

    #[test]
    fn malformed_records_are_errors() {
        let mut truncated = pascal_list(&["Close.vi"]);
        truncated.pop();
        let mut trailing = pascal_list(&["Close.vi"]);
        trailing.push(0);
        let mut too_many = pascal_list(&["a"]);
        too_many[3] = 2;
        let mut huge = vec![0xff; 4];
        huge.push(0);
        for items in [truncated, trailing, too_many, huge] {
            let bytes = menu_bytes(items);
            let rsrc = Rsrc::parse(&bytes).unwrap();
            assert!(rsrc.menu().unwrap().items(INDEX).is_err());
        }
        let mut short_path = 1u32.to_be_bytes().to_vec();
        short_path.extend(&path(&["<vilib>"])[..6]);
        let mut trailing_path = 1u32.to_be_bytes().to_vec();
        trailing_path.extend(path(&["<vilib>"]));
        trailing_path.push(0);
        for paths in [short_path, trailing_path] {
            let bytes = RsrcBuilder::new(FileType::Menu)
                .add_section(*b"LPTH", INDEX, paths)
                .build()
                .unwrap();
            let rsrc = Rsrc::parse(&bytes).unwrap();
            assert!(rsrc.menu().unwrap().paths(INDEX).is_err());
        }
    }
}
