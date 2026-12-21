//! Typed decoders for LabVIEW RSRC metadata blocks (`LVSR`, `BDPW`, `STRG`, `CONP`, `DTHP`).
//!
//! Offsets and bit semantics were researched using pylabview, pylavi and
//! labview-mcp; see `THIRD_PARTY_NOTICES.md` and the `LVSR` entry of the format
//! atlas for which interpretations are single-source or disputed.

use crate::{Error, Result, Version, vctp};

/// `viType` value identifying a global VI (no connector pane).
pub const GLOBAL_VI_TYPE: u16 = 4;
/// `viType` value identifying a polymorphic VI (no connector pane).
pub const POLYMORPHIC_VI_TYPE: u16 = 11;

const EMPTY_PASSWORD_MD5: [u8; 16] = [
    0xd4, 0x1d, 0x8c, 0xd9, 0x8f, 0x00, 0xb2, 0x04, 0xe9, 0x80, 0x09, 0x98, 0xec, 0xf8, 0x42, 0x7e,
];

/// Reentrancy setting encoded by `execFlags` bits 5, 7 and 24; see
/// [`Lvsr::reentrancy`].
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum Reentrancy {
    /// Neither bit 5 nor bit 24 is set.
    NonReentrant,
    /// Bit 5 or bit 24 is set, and so is bit 7.
    SharedClones,
    /// Bit 5 or bit 24 is set and bit 7 is clear.
    PreallocatedClones,
}

/// Decoded header fields of an `LVSR` save record.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Lvsr {
    version_word: u32,
    exec_flags: u32,
    vi_flags2: u32,
    instrument_state: u32,
    exec_priority: u16,
    vi_type: u16,
    preferred_exec_system: i32,
    inline_storage: Option<u8>,
}

impl Lvsr {
    /// Parses the fixed leading fields of an `LVSR` payload (at least 68 bytes).
    ///
    /// The inline-storage byte at offset 136 is read only when the payload is
    /// long enough to hold it; shorter records report it as absent.
    pub fn parse(payload: &[u8]) -> Result<Self> {
        if payload.len() < 68 {
            return Err(Error::malformed("truncated LVSR save record"));
        }
        Ok(Self {
            version_word: u32::from_be_bytes(payload[0..4].try_into().expect("u32")),
            exec_flags: u32::from_be_bytes(payload[4..8].try_into().expect("u32")),
            vi_flags2: u32::from_be_bytes(payload[8..12].try_into().expect("u32")),
            instrument_state: u32::from_be_bytes(payload[24..28].try_into().expect("u32")),
            exec_priority: u16::from_be_bytes([payload[32], payload[33]]),
            vi_type: u16::from_be_bytes([payload[34], payload[35]]),
            preferred_exec_system: i32::from_be_bytes(payload[36..40].try_into().expect("i32")),
            inline_storage: payload.get(136).copied(),
        })
    }

    /// Rewrites `viFlags2` (offset 8) in a raw `LVSR` payload.
    ///
    /// Every other byte, including any beyond the fixed fields, is left as it
    /// was: dropping those bytes breaks the `BDPW` hash that covers the record
    /// (decision 0050). The caller is responsible for recomputing that hash.
    ///
    /// # Errors
    ///
    /// Returns `Malformed` if the payload is shorter than the fixed fields.
    pub fn patch_vi_flags2(payload: &mut [u8], update: impl FnOnce(u32) -> u32) -> Result<()> {
        patch_word(payload, 8, update)
    }

    /// Rewrites `instrState` (offset 24) in a raw `LVSR` payload, with the same
    /// guarantees as [`Lvsr::patch_vi_flags2`].
    pub fn patch_instrument_state(
        payload: &mut [u8],
        update: impl FnOnce(u32) -> u32,
    ) -> Result<()> {
        patch_word(payload, 24, update)
    }

    /// Returns the raw packed version word stored at offset 0.
    pub fn version_word(&self) -> u32 {
        self.version_word
    }

    /// Decodes the saved LabVIEW version from the version word.
    pub fn version(&self) -> Result<Version> {
        Version::from_word(self.version_word)
    }

    /// Returns the raw `execFlags` word stored at offset 4.
    pub fn exec_flags(&self) -> u32 {
        self.exec_flags
    }

    /// Returns the raw `viFlags2` word stored at offset 8.
    pub fn vi_flags2(&self) -> u32 {
        self.vi_flags2
    }

    /// Returns the raw `instrState` word stored at offset 24.
    pub fn instrument_state(&self) -> u32 {
        self.instrument_state
    }

    /// Returns the `viType` field stored at offset 34.
    pub fn vi_type(&self) -> u16 {
        self.vi_type
    }

    /// Returns the raw `execPrio` field stored at offset 32.
    ///
    /// labview-mcp measured 0 (background), 1 (normal) and 5 (subroutine, with
    /// [`Lvsr::is_subroutine`] set); the intermediate names are not established.
    pub fn exec_priority(&self) -> u16 {
        self.exec_priority
    }

    /// Returns the signed `prefExecSyst` field stored at offset 36 (-1 is "same as caller").
    pub fn preferred_exec_system(&self) -> i32 {
        self.preferred_exec_system
    }

    /// Returns the `inlineStg` byte at offset 136, if the record is long enough.
    ///
    /// labview-mcp measured 2 (inline enabled) and 1 (disabled); the layout of
    /// this byte by release is reference-derived.
    pub fn inline_storage(&self) -> Option<u8> {
        self.inline_storage
    }

    /// Reports whether "Suspend when called" (`execFlags` bit 12) is set.
    ///
    /// This is not a breakpoint flag; see [`Lvsr::has_breakpoints`].
    pub fn suspend_when_called(&self) -> bool {
        self.exec_flags & (1 << 12) != 0
    }

    /// Reports whether "Run when opened" (`execFlags` bit 14) is set.
    pub fn run_when_opened(&self) -> bool {
        self.exec_flags & (1 << 14) != 0
    }

    /// Reports whether the owning library is protected (`execFlags` bit 13).
    pub fn library_protected(&self) -> bool {
        self.exec_flags & (1 << 13) != 0
    }

    /// Reports whether the VI has subroutine priority (`execFlags` bit 17).
    pub fn is_subroutine(&self) -> bool {
        self.exec_flags & (1 << 17) != 0
    }

    /// Decodes the reentrancy setting from `execFlags` bits 5, 7 and 24.
    ///
    /// A VI is reentrant when bit 5 (`IsReentrant`) or bit 24 (`SaveParallel`)
    /// is set; bit 7 then selects shared over preallocated clones, and is
    /// ignored on a non-reentrant VI, where it can be a stale leftover. This
    /// follows pylavi's checks and lvkit's survey of 4,799 files, in which no
    /// file sets both bits and 206 VIs that LabVIEW requires to be reentrant
    /// set only bit 24. labview-mcp's measured writes (bits 5 and 7 for shared,
    /// bits 5 and 24 for preallocated) are consistent with the rule.
    pub fn reentrancy(&self) -> Reentrancy {
        let bit = |n: u32| self.exec_flags & (1 << n) != 0;
        match (bit(5) || bit(24), bit(7)) {
            (false, _) => Reentrancy::NonReentrant,
            (true, true) => Reentrancy::SharedClones,
            (true, false) => Reentrancy::PreallocatedClones,
        }
    }

    /// Reports whether "Inline subVI into calling VIs" (`viFlags2` bit 17) is set.
    pub fn should_inline(&self) -> bool {
        self.vi_flags2 & (1 << 17) != 0
    }

    /// Reports whether "Clear indicators when called" (`viFlags2` bit 24) is set.
    pub fn clear_indicators_when_called(&self) -> bool {
        self.vi_flags2 & (1 << 24) != 0
    }

    /// Reports whether "Separate compiled code from source file" (`viFlags2` bit 10) is set.
    pub fn separate_compiled_code(&self) -> bool {
        self.vi_flags2 & (1 << 10) != 0
    }

    /// Reports whether "Allow debugging" (`instrState` bit 9) is set.
    pub fn debugging_enabled(&self) -> bool {
        self.instrument_state & (1 << 9) != 0
    }

    /// Reports whether the saved breakpoints-set flag (`instrState` bit 29) is set.
    ///
    /// Only pylavi labels this bit; pylabview leaves it unknown. Use
    /// [`Lvsr::suspend_when_called`] for the measured execution setting.
    pub fn has_breakpoints(&self) -> bool {
        self.instrument_state & 0x2000_0000 != 0
    }

    /// Reports whether automatic error handling (`viFlags2` bit 29) is set.
    pub fn auto_error_handling(&self) -> bool {
        self.vi_flags2 & 0x2000_0000 != 0
    }

    /// Reports whether this save record belongs to a global VI.
    pub fn is_global(&self) -> bool {
        self.vi_type == GLOBAL_VI_TYPE
    }

    /// Reports whether this save record belongs to a polymorphic VI.
    pub fn is_polymorphic(&self) -> bool {
        self.vi_type == POLYMORPHIC_VI_TYPE
    }
}

fn patch_word(payload: &mut [u8], offset: usize, update: impl FnOnce(u32) -> u32) -> Result<()> {
    if payload.len() < 68 {
        return Err(Error::malformed("truncated LVSR save record"));
    }
    let word = payload[offset..offset + 4].try_into().expect("four bytes");
    let updated = update(u32::from_be_bytes(word));
    payload[offset..offset + 4].copy_from_slice(&updated.to_be_bytes());
    Ok(())
}

/// Decoded `BDPW` block-diagram password metadata without exposing raw hashes.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Bdpw {
    has_password: bool,
    chunk_count: usize,
}

impl Bdpw {
    /// Validates a `BDPW` 16-byte hash list and checks whether a password is set.
    pub fn parse(payload: &[u8]) -> Result<Self> {
        if payload.len() < 16 || !payload.len().is_multiple_of(16) {
            return Err(Error::malformed("invalid BDPW password hash list"));
        }
        Ok(Self {
            has_password: payload[..16] != EMPTY_PASSWORD_MD5,
            chunk_count: payload.len() / 16,
        })
    }

    /// Reports whether the password MD5 differs from the empty-string MD5.
    pub fn has_password(&self) -> bool {
        self.has_password
    }

    /// Returns the number of 16-byte hash chunks stored in the `BDPW` block.
    pub fn chunk_count(&self) -> usize {
        self.chunk_count
    }
}

/// Decodes the first string from a `STRG` section 0 payload (the VI description).
///
/// Returns `Ok(None)` when the pre-4.0 string list has zero entries.
pub fn parse_strg_description(payload: &[u8], version: Version) -> Result<Option<&[u8]>> {
    let (count_size, length_size) = if version.major >= 4 { (0, 4) } else { (4, 1) };
    let string_count = if count_size == 0 {
        1
    } else {
        number(payload, 0)?
    };
    if string_count == 0 {
        return Ok(None);
    }
    if string_count > payload.len().saturating_sub(count_size) / length_size {
        return Err(Error::malformed("truncated STRG string list"));
    }
    let description_length = if length_size == 4 {
        number(payload, count_size)?
    } else {
        usize::from(slice(payload, count_size, length_size)?[0])
    };
    let description_offset = count_size + length_size;
    let description = slice(payload, description_offset, description_length)?;
    Ok(Some(description))
}

/// Decodes the 1-based type index stored in a 2-byte `CONP` payload.
pub fn parse_conp_type_id(payload: &[u8]) -> Result<usize> {
    if payload.len() != 2 {
        return Err(Error::unsupported("unsupported CONP payload size"));
    }
    Ok(usize::from(u16::from_be_bytes([payload[0], payload[1]])))
}

/// `DTHP`'s `(count, index_shift)` slice of the `VCTP` type pool.
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Dthp {
    pub count: usize,
    pub index_shift: usize,
}

impl Dthp {
    /// Parses a `DTHP` payload. LabVIEW omits `index_shift` when `count` is zero.
    pub fn parse(payload: &[u8]) -> Result<Self> {
        let mut cursor = 0;
        let count = vctp::read_variable(payload, &mut cursor)?;
        let index_shift = if count == 0 {
            0
        } else {
            vctp::read_variable(payload, &mut cursor)?
        };
        if cursor != payload.len() {
            return Err(Error::malformed("unexpected DTHP heap type slice layout"));
        }
        Ok(Self { count, index_shift })
    }
}

fn slice(bytes: &[u8], offset: usize, length: usize) -> Result<&[u8]> {
    let end = offset
        .checked_add(length)
        .ok_or_else(|| Error::malformed("block range overflow"))?;
    bytes
        .get(offset..end)
        .ok_or_else(|| Error::malformed("truncated block payload"))
}

fn number(bytes: &[u8], offset: usize) -> Result<usize> {
    let word = slice(bytes, offset, 4)?;
    usize::try_from(u32::from_be_bytes([word[0], word[1], word[2], word[3]]))
        .map_err(|_| Error::limit("block offset is too large for this platform"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decodes_lvsr_flags_version_and_vi_type() {
        let mut payload = vec![0u8; 68];
        payload[0..4].copy_from_slice(&0x2400_8000u32.to_be_bytes());
        payload[8..12].copy_from_slice(&((1u32 << 10) | 0x2000_0000).to_be_bytes());
        payload[24..28].copy_from_slice(&((1u32 << 9) | 0x2000_0000).to_be_bytes());
        payload[34..36].copy_from_slice(&GLOBAL_VI_TYPE.to_be_bytes());

        let lvsr = Lvsr::parse(&payload).unwrap();
        assert_eq!(lvsr.version().unwrap().major, 24);
        assert!(lvsr.separate_compiled_code());
        assert!(lvsr.debugging_enabled());
        assert!(lvsr.has_breakpoints());
        assert!(lvsr.auto_error_handling());
        assert!(lvsr.is_global());
        assert!(!lvsr.is_polymorphic());
        assert!(Lvsr::parse(&payload[..67]).is_err());
    }

    #[test]
    fn decodes_execution_settings() {
        let mut payload = vec![0u8; 137];
        let exec = (1u32 << 5) | (1 << 12) | (1 << 14) | (1 << 17) | (1 << 24);
        payload[4..8].copy_from_slice(&exec.to_be_bytes());
        payload[8..12].copy_from_slice(&((1u32 << 17) | (1 << 24)).to_be_bytes());
        payload[32..34].copy_from_slice(&5u16.to_be_bytes());
        payload[36..40].copy_from_slice(&(-1i32).to_be_bytes());
        payload[136] = 2;

        let lvsr = Lvsr::parse(&payload).unwrap();
        assert!(lvsr.suspend_when_called());
        assert!(lvsr.run_when_opened());
        assert!(lvsr.is_subroutine());
        assert!(!lvsr.library_protected());
        assert!(lvsr.should_inline());
        assert!(lvsr.clear_indicators_when_called());
        assert_eq!(lvsr.exec_priority(), 5);
        assert_eq!(lvsr.preferred_exec_system(), -1);
        assert_eq!(lvsr.inline_storage(), Some(2));
        assert_eq!(lvsr.reentrancy(), Reentrancy::PreallocatedClones);
        assert_eq!(Lvsr::parse(&payload[..68]).unwrap().inline_storage(), None);
    }

    #[test]
    fn reentrancy_follows_either_reentrant_bit_and_the_shared_bit() {
        let decode = |exec: u32| {
            let mut payload = vec![0u8; 68];
            payload[4..8].copy_from_slice(&exec.to_be_bytes());
            Lvsr::parse(&payload).unwrap().reentrancy()
        };
        assert_eq!(decode(0), Reentrancy::NonReentrant);
        assert_eq!(decode(1 << 7), Reentrancy::NonReentrant);
        assert_eq!(decode((1 << 5) | (1 << 7)), Reentrancy::SharedClones);
        assert_eq!(decode((1 << 24) | (1 << 7)), Reentrancy::SharedClones);
        assert_eq!(decode(1 << 5), Reentrancy::PreallocatedClones);
        assert_eq!(decode(1 << 24), Reentrancy::PreallocatedClones);
        assert_eq!(decode((1 << 5) | (1 << 24)), Reentrancy::PreallocatedClones);
    }

    #[test]
    fn decodes_bdpw_empty_and_nonempty_hashes() {
        assert!(!Bdpw::parse(&EMPTY_PASSWORD_MD5).unwrap().has_password());
        let mut protected = [0x11u8; 32];
        protected[16..].copy_from_slice(&EMPTY_PASSWORD_MD5);
        let parsed = Bdpw::parse(&protected).unwrap();
        assert!(parsed.has_password());
        assert_eq!(parsed.chunk_count(), 2);
        assert!(Bdpw::parse(&[0u8; 15]).is_err());
    }

    #[test]
    fn decodes_dthp_slices_and_rejects_unexpected_layouts() {
        assert_eq!(
            Dthp::parse(&[0, 11, 0, 3]).unwrap(),
            Dthp {
                count: 11,
                index_shift: 3
            }
        );
        assert_eq!(
            Dthp::parse(&[0, 0]).unwrap(),
            Dthp {
                count: 0,
                index_shift: 0
            }
        );
        assert!(Dthp::parse(&[0, 11]).is_err());
        assert!(Dthp::parse(&[0, 1, 0, 3, 0]).is_err());
    }

    #[test]
    fn rejects_truncated_block_payloads_without_panicking() {
        let lvsr = vec![0u8; 68];
        assert!(Lvsr::parse(&lvsr).is_ok());
        for len in 0..lvsr.len() {
            assert!(Lvsr::parse(&lvsr[..len]).is_err(), "LVSR prefix {len}");
        }

        let bdpw = [0x11u8; 32];
        for len in 0..bdpw.len() {
            assert_eq!(
                Bdpw::parse(&bdpw[..len]).is_ok(),
                len == 16,
                "BDPW prefix {len}"
            );
        }

        let dthp = [0u8, 11, 0, 3];
        for len in 0..dthp.len() {
            assert!(Dthp::parse(&dthp[..len]).is_err(), "DTHP prefix {len}");
        }
    }

    #[test]
    fn patches_lvsr_words_without_touching_other_bytes() {
        let mut payload = vec![0xAB; 75];
        let original = payload.clone();
        Lvsr::patch_vi_flags2(&mut payload, |flags| flags ^ 0x0F0F_0F0F).unwrap();
        Lvsr::patch_instrument_state(&mut payload, |state| state ^ 0xFFFF_FFFF).unwrap();
        for (offset, (after, before)) in payload.iter().zip(&original).enumerate() {
            let patched = (8..12).contains(&offset) || (24..28).contains(&offset);
            assert_eq!(after != before, patched, "byte {offset}");
        }
        let lvsr = Lvsr::parse(&payload).unwrap();
        assert_eq!(lvsr.vi_flags2(), 0xABAB_ABAB ^ 0x0F0F_0F0F);
        assert_eq!(lvsr.instrument_state(), 0xABAB_ABAB ^ 0xFFFF_FFFF);
        assert!(Lvsr::patch_vi_flags2(&mut [0; 67], |flags| flags).is_err());
    }
}
