//! Decoder for the mutation history of a LabVIEW class (`NI.LVClass.Geneology`).
//!
//! The history records one entry per saved class version: the private data
//! type, the field index map, the default values and the parent class the
//! version inherited from. The layout was read off LabVIEW's saves by
//! labview-mcp and confirmed here on WireLint and labview-mcp fixtures; see the
//! XML atlas and `THIRD_PARTY_NOTICES.md`. Only plain scalar fields (numeric,
//! enumeration, boolean, string and path) are supported, because the size of a
//! field's default data must be known to find the entry's parent section.

use crate::vctp::read_td_header;
use crate::{Error, Pth, Reader, Result};

const MAX_NAME_PARTS: usize = 16;
const MAX_ENTRIES: usize = 65_536;
const MAX_TYPES: usize = 65_536;
/// Bytes that follow the parent's path: one pad byte, the parent's version word,
/// nine bytes that are zero in every sample, and a count of class-name strings.
const PARENT_TRAILER_LEN: usize = 15;
/// Bound on the class-name strings after a parent section.
const MAX_RELATED_NAMES: usize = 4096;

/// A parsed class mutation history.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ClassHistory {
    /// The class's qualified name parts: owning libraries, then the class file.
    pub class_name: Vec<Vec<u8>>,
    /// One entry per saved class version, oldest first.
    pub entries: Vec<HistoryEntry>,
}

/// One saved version of a class.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct HistoryEntry {
    /// The class version as four `u16` parts (`NI.Lib.Version`).
    pub version: [u16; 4],
    /// The byte that follows the version; zero in every sample.
    pub flag: u8,
    /// The flattened type descriptors: each field's, then the class type definition.
    pub types: Vec<Vec<u8>>,
    /// Index into [`HistoryEntry::types`] of the private data type definition.
    pub type_def_index: u16,
    /// For each field, its index in the previous version, or -1 for a new field.
    pub field_map: Vec<i32>,
    /// The fields' flattened default values, concatenated.
    pub defaults: Vec<u8>,
    /// The parent class the version inherits from.
    pub parent: ParentSection,
}

/// The parent class recorded by a history entry.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ParentSection {
    /// Qualified name parts, owning libraries first, for example
    /// `Actor Framework.lvlib` then `Actor.lvclass`; `LabVIEW Object` at the root.
    pub name: Vec<Vec<u8>>,
    /// The recorded path; empty in every sample, including parents in `vi.lib`.
    pub path: Pth,
    /// The word after the pad byte that follows the path, `0x26008000` in
    /// LabVIEW 2026 samples (a saved version word).
    pub version_word: u32,
    /// The fifteen bytes after the path, including the pad byte, the version word
    /// and, in the last byte, the number of names in [`ParentSection::related`].
    pub trailer: [u8; PARENT_TRAILER_LEN],
    /// Class names stored after the trailer, each as a `u32` length and bytes.
    ///
    /// The count is the trailer's last byte. Samples hold none, the class's own
    /// file name, or several qualified names of the parent chain; what the list
    /// means is not established.
    pub related: Vec<Vec<u8>>,
}

impl ClassHistory {
    /// Parses the decoded bytes of a class's `NI.LVClass.Geneology` value.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` when a record is truncated, counts are out of
    /// bounds or bytes remain after the last entry, and `Unsupported` when a
    /// field type has no known default data size.
    pub fn parse(bytes: &[u8]) -> Result<Self> {
        let mut reader = Reader::new(bytes);
        let class_name = read_names(&mut reader)?;
        reader.align(2)?;
        read_path(&mut reader, bytes)?;
        reader.align(4)?;
        let entry_count = reader.count(MAX_ENTRIES)?;
        let mut entries = Vec::with_capacity(entry_count.min(64));
        for _ in 0..entry_count {
            reader.align(2)?;
            entries.push(read_entry(&mut reader, bytes)?);
        }
        if reader.remaining() != 0 {
            return Err(Error::malformed(
                "bytes remain after the last history entry",
            ));
        }
        Ok(Self {
            class_name,
            entries,
        })
    }

    /// Returns the parent of the newest entry, the class's current parent.
    pub fn current_parent(&self) -> Option<&ParentSection> {
        self.entries.last().map(|entry| &entry.parent)
    }

    /// Finds the newest entry's parent section by searching back from the end
    /// of the history, without walking the entries.
    ///
    /// Unlike [`ClassHistory::parse`] this works for classes whose fields are
    /// not plain scalars, because it never needs a field's default size. The
    /// section must end the history: a path record, then the fifteen trailer
    /// bytes. The name parts are found by looking for a part count that makes the
    /// names end exactly at the path.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` when no section of that shape ends the history.
    pub fn last_parent(bytes: &[u8]) -> Result<ParentSection> {
        for path_at in (0..bytes.len()).rev() {
            if bytes.get(path_at..path_at + 4) != Some(b"PTH0") {
                continue;
            }
            let Ok((path, used)) = Pth::parse_prefix(&bytes[path_at..]) else {
                continue;
            };
            let trailer_at = path_at + used;
            let Some(trailer) = bytes
                .get(trailer_at..trailer_at + PARENT_TRAILER_LEN)
                .and_then(|trailer| <[u8; PARENT_TRAILER_LEN]>::try_from(trailer).ok())
            else {
                continue;
            };
            let mut reader = Reader::new(&bytes[trailer_at + PARENT_TRAILER_LEN..]);
            let count = usize::from(trailer[PARENT_TRAILER_LEN - 1]);
            let Ok(related) = read_related(&mut reader, count) else {
                continue;
            };
            if reader.remaining() != 0 {
                continue;
            }
            if let Some(name) = names_ending_at(bytes, path_at) {
                let version_word =
                    u32::from_be_bytes([trailer[1], trailer[2], trailer[3], trailer[4]]);
                return Ok(ParentSection {
                    name,
                    path,
                    version_word,
                    trailer,
                    related,
                });
            }
        }
        Err(Error::malformed(
            "history does not end with a parent section",
        ))
    }
}

/// Finds a name list (`u32` part count, then Pascal strings) that ends at
/// `path_at` after padding to an even offset.
fn names_ending_at(bytes: &[u8], path_at: usize) -> Option<Vec<Vec<u8>>> {
    for start in (0..path_at.saturating_sub(4)).rev() {
        let count = u32::from_be_bytes(bytes.get(start..start + 4)?.try_into().ok()?);
        if !(1..=MAX_NAME_PARTS as u32).contains(&count) {
            continue;
        }
        let mut at = start + 4;
        let mut parts = Vec::new();
        for _ in 0..count {
            let Some(length) = bytes.get(at).map(|length| usize::from(*length)) else {
                break;
            };
            let Some(part) = bytes.get(at + 1..at + 1 + length) else {
                break;
            };
            if length == 0 || !part.iter().all(|byte| (0x20..0x7F).contains(byte)) {
                break;
            }
            parts.push(part.to_vec());
            at += 1 + length;
        }
        if parts.len() == count as usize && (at + 1) & !1 == path_at {
            return Some(parts);
        }
    }
    None
}

fn read_names(reader: &mut Reader<'_>) -> Result<Vec<Vec<u8>>> {
    let count = reader.count(MAX_NAME_PARTS)?;
    if count == 0 {
        return Err(Error::malformed("history name has no parts"));
    }
    (0..count)
        .map(|_| reader.pascal_u8().map(<[u8]>::to_vec))
        .collect()
}

fn read_path(reader: &mut Reader<'_>, bytes: &[u8]) -> Result<Pth> {
    let (path, used) = Pth::parse_prefix(&bytes[reader.position()..])?;
    reader.take(used)?;
    Ok(path)
}

fn read_entry(reader: &mut Reader<'_>, bytes: &[u8]) -> Result<HistoryEntry> {
    let version = [reader.u16()?, reader.u16()?, reader.u16()?, reader.u16()?];
    let flag = reader.u8()?;
    let type_count = reader.count(MAX_TYPES)?;
    let mut types = Vec::with_capacity(type_count.min(64));
    let mut codes = Vec::with_capacity(type_count.min(64));
    for _ in 0..type_count {
        let start = reader.position();
        let mut cursor = start;
        let (code, _, length) = read_td_header(bytes, &mut cursor)?;
        types.push(reader.take(length)?.to_vec());
        codes.push(code);
    }
    let marker = reader.u16()?;
    if marker != 1 {
        return Err(Error::unsupported("history entry marker is not 1"));
    }
    let type_def_index = reader.u16()?;
    let field_count = reader.count(type_count)?;
    let field_map = (0..field_count)
        .map(|_| reader.u32().map(|value| value as i32))
        .collect::<Result<Vec<_>>>()?;
    let defaults_start = reader.position();
    for code in codes.iter().take(field_count) {
        let length = default_length(*code, &bytes[reader.position()..])?;
        reader.take(length)?;
    }
    let defaults = bytes[defaults_start..reader.position()].to_vec();
    reader.align(4)?;
    let name = read_names(reader)?;
    reader.align(2)?;
    let path = read_path(reader, bytes)?;
    let trailer: [u8; PARENT_TRAILER_LEN] = reader
        .take(PARENT_TRAILER_LEN)?
        .try_into()
        .expect("fixed trailer length");
    let version_word = u32::from_be_bytes([trailer[1], trailer[2], trailer[3], trailer[4]]);
    let related = read_related(reader, usize::from(trailer[PARENT_TRAILER_LEN - 1]))?;
    Ok(HistoryEntry {
        version,
        flag,
        types,
        type_def_index,
        field_map,
        defaults,
        parent: ParentSection {
            name,
            path,
            version_word,
            trailer,
            related,
        },
    })
}

fn read_related(reader: &mut Reader<'_>, count: usize) -> Result<Vec<Vec<u8>>> {
    if count > MAX_RELATED_NAMES {
        return Err(Error::limit("too many class names after a parent section"));
    }
    (0..count)
        .map(|_| {
            let length = reader.count(usize::from(u16::MAX))?;
            reader.take(length).map(<[u8]>::to_vec)
        })
        .collect()
}

/// The flattened default size of a plain scalar field of descriptor `code`.
fn default_length(code: u8, data: &[u8]) -> Result<usize> {
    let word = |at: usize| -> Result<usize> {
        let bytes = data
            .get(at..at + 4)
            .ok_or_else(|| Error::malformed("truncated history default value"))?;
        usize::try_from(u32::from_be_bytes(bytes.try_into().expect("four bytes")))
            .map_err(|_| Error::limit("history default length exceeds platform limit"))
    };
    Ok(match code {
        0x01 | 0x05 | 0x15 | 0x21 => 1,
        0x02 | 0x06 | 0x16 => 2,
        0x03 | 0x07 | 0x09 | 0x17 => 4,
        0x04 | 0x08 | 0x0A | 0x0C | 0x18 => 8,
        0x0B | 0x0D => 16,
        0x0E => 32,
        0x30 => 4usize.saturating_add(word(0)?),
        0x32 => 8usize.saturating_add(word(4)?),
        _ => {
            return Err(Error::unsupported(format!(
                "history field type {code:#04x} has no known default size"
            )));
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pascal(out: &mut Vec<u8>, text: &str) {
        out.push(u8::try_from(text.len()).unwrap());
        out.extend_from_slice(text.as_bytes());
    }

    fn pad(out: &mut Vec<u8>, to: usize) {
        while !out.len().is_multiple_of(to) {
            out.push(0);
        }
    }

    /// A synthetic history with one field entry and one empty-class entry.
    fn sample() -> Vec<u8> {
        let mut out = vec![0, 0, 0, 1];
        pascal(&mut out, "Sample.lvclass");
        pad(&mut out, 2);
        out.extend_from_slice(b"PTH0\0\0\0\0\0\0\0\0");
        pad(&mut out, 4);
        out.extend_from_slice(&2u32.to_be_bytes());
        for (version, with_field, parent) in
            [(0u16, true, "LabVIEW Object"), (1, false, "Parent.lvclass")]
        {
            pad(&mut out, 2);
            for part in [1u16, 0, 0, version] {
                out.extend_from_slice(&part.to_be_bytes());
            }
            out.push(0);
            let types: Vec<Vec<u8>> = if with_field {
                // a U32 field then a cluster-like descriptor
                vec![vec![0, 4, 0, 0x07], vec![0, 4, 0, 0x50]]
            } else {
                vec![vec![0, 4, 0, 0x50]]
            };
            out.extend_from_slice(&u32::try_from(types.len()).unwrap().to_be_bytes());
            for td in &types {
                out.extend_from_slice(td);
            }
            out.extend_from_slice(&1u16.to_be_bytes());
            out.extend_from_slice(&u16::try_from(types.len() - 1).unwrap().to_be_bytes());
            let fields = u32::try_from(types.len() - 1).unwrap();
            out.extend_from_slice(&fields.to_be_bytes());
            for _ in 0..fields {
                out.extend_from_slice(&(-1i32).to_be_bytes());
            }
            if with_field {
                out.extend_from_slice(&5u32.to_be_bytes());
            }
            pad(&mut out, 4);
            out.extend_from_slice(&1u32.to_be_bytes());
            pascal(&mut out, parent);
            pad(&mut out, 2);
            out.extend_from_slice(b"PTH0\0\0\0\0\0\0\0\0");
            let mut trailer = [0u8; PARENT_TRAILER_LEN];
            trailer[1..5].copy_from_slice(&0x2600_8000u32.to_be_bytes());
            out.extend_from_slice(&trailer);
        }
        out
    }

    #[test]
    fn parses_entries_fields_and_parents() {
        let history = ClassHistory::parse(&sample()).unwrap();
        assert_eq!(history.class_name, [b"Sample.lvclass".to_vec()]);
        assert_eq!(history.entries.len(), 2);
        let first = &history.entries[0];
        assert_eq!(first.version, [1, 0, 0, 0]);
        assert_eq!(first.field_map, [-1]);
        assert_eq!(first.defaults, 5u32.to_be_bytes());
        assert_eq!(first.parent.name, [b"LabVIEW Object".to_vec()]);
        let parent = history.current_parent().unwrap();
        assert_eq!(parent.name, [b"Parent.lvclass".to_vec()]);
        assert_eq!(parent.version_word, 0x2600_8000);
    }

    #[test]
    fn finds_the_last_parent_without_walking_the_entries() {
        let mut bytes = sample();
        let parent = ClassHistory::last_parent(&bytes).unwrap();
        assert_eq!(parent.name, [b"Parent.lvclass".to_vec()]);
        assert_eq!(parent.version_word, 0x2600_8000);
        // An unknown field type breaks the full parse but not the search.
        let position = bytes
            .windows(4)
            .position(|window| window == [0, 4, 0, 0x07])
            .unwrap();
        bytes[position + 3] = 0x70;
        assert!(ClassHistory::parse(&bytes).is_err());
        assert_eq!(
            ClassHistory::last_parent(&bytes).unwrap().name,
            [b"Parent.lvclass".to_vec()]
        );
        assert!(ClassHistory::last_parent(&bytes[..10]).is_err());
    }

    #[test]
    fn rejects_trailing_bytes_truncation_and_unknown_field_types() {
        let mut extra = sample();
        extra.push(0);
        assert!(ClassHistory::parse(&extra).is_err());
        let bytes = sample();
        for len in 0..bytes.len() {
            assert!(ClassHistory::parse(&bytes[..len]).is_err(), "prefix {len}");
        }
        let mut object_field = sample();
        let position = object_field
            .windows(4)
            .position(|window| window == [0, 4, 0, 0x07])
            .unwrap();
        object_field[position + 3] = 0x70;
        assert!(matches!(
            ClassHistory::parse(&object_field),
            Err(Error::Unsupported(_))
        ));
    }
}
