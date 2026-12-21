//! Read-only survey of LabVIEW binary files, used to check the format atlas
//! against saved files.
//!
//! Usage: `cargo run --example survey -- <directory> [--files] [--check]`
//!
//! The directory is searched recursively for `.vi`, `.vim`, `.vit` and `.ctl`
//! files. Nothing is copied or modified. The report counts, per saved
//! version, `LVSR` sizes and flag bits, heap and `BDPW` blocks, link kinds and
//! list identifiers, path kinds and type descriptor codes. With `--files`, one
//! summary line per file is printed first. With `--check` the exit status is
//! non-zero when any file failed to parse, for use in a local pre-commit hook. The output describes only the files
//! given, so state which corpus a result came from when recording it.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use lv_file_format::vctp::read_td_header;
use lv_file_format::{
    Coding, EncodedProperty, LinkBlock, LinkParseMode, Pth, Rsrc, Vctp, XmlDocument, XmlKind,
};

type Counter = BTreeMap<String, usize>;

#[derive(Default)]
struct Report {
    sections: BTreeMap<&'static str, Counter>,
}

impl Report {
    fn add(&mut self, section: &'static str, key: impl Into<String>) {
        *self
            .sections
            .entry(section)
            .or_default()
            .entry(key.into())
            .or_default() += 1;
    }

    fn add_bits(&mut self, section: &'static str, word: u32) {
        for bit in (0..32).filter(|bit| word & (1 << bit) != 0) {
            self.add(section, format!("bit {bit:02}"));
        }
    }

    fn print(&self) {
        for (title, counter) in &self.sections {
            println!("\n## {title}");
            for (key, count) in counter {
                println!("{count:5}  {key}");
            }
        }
    }
}

fn collect(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
        } else if path
            .extension()
            .and_then(|ext| ext.to_str())
            .is_some_and(|ext| matches!(ext, "vi" | "vim" | "vit" | "ctl" | "lvlib" | "lvclass"))
        {
            found.push(path);
        }
    }
}

fn hex(bytes: &[u8]) -> String {
    bytes.iter().map(|byte| format!("{byte:02x}")).collect()
}

/// Reads a `TM80` type map as pylabview describes it: a variable-width count, an
/// index shift when the count is non-zero, then one variable-width flag word per
/// entry. Reports the flag bits and whether the bytes are used exactly.
fn survey_type_map(section: &lv_file_format::SectionRef<'_>, report: &mut Report) {
    let Ok(decoded) = section.decode(Coding::Zlib) else {
        report.add("TM80", "zlib decode failed");
        return;
    };
    let data = decoded.as_ref();
    let mut pos = 0;
    let mut read = || -> Option<usize> {
        let first = u16::from_be_bytes(data.get(pos..pos + 2)?.try_into().ok()?);
        if first & 0x8000 == 0 {
            pos += 2;
            return Some(usize::from(first));
        }
        let second = u16::from_be_bytes(data.get(pos + 2..pos + 4)?.try_into().ok()?);
        pos += 4;
        Some((usize::from(first & 0x7FFF) << 16) | usize::from(second))
    };
    let Some(count) = read() else {
        report.add("TM80", "truncated count");
        return;
    };
    let shift = if count > 0 { read() } else { Some(0) };
    report.add(
        "TM80 entries and index shift",
        format!("{count} entries, shift {shift:?}"),
    );
    for _ in 0..count {
        let Some(flags) = read() else {
            report.add("TM80", "truncated flags");
            return;
        };
        report.add_bits("TM80 flag bits", flags as u32);
    }
    report.add(
        "TM80",
        if pos == data.len() {
            "entries end exactly at the section end"
        } else {
            "bytes remain after the entries"
        },
    );
}

/// Walks a `VITS` block as lvkit describes it: a `u32` tag count, then per tag a
/// `u32` name length and name, and a `u32` value size and flattened Variant.
fn survey_tags(data: &[u8], report: &mut Report) {
    let u32_at = |pos: usize| -> Option<usize> {
        let bytes = data.get(pos..pos + 4)?;
        usize::try_from(u32::from_be_bytes(bytes.try_into().ok()?)).ok()
    };
    let Some(count) = u32_at(0) else {
        report.add("VITS", "shorter than four bytes");
        return;
    };
    report.add("VITS tag count", count.to_string());
    let mut pos = 4;
    for _ in 0..count {
        let Some(name_len) = u32_at(pos) else {
            report.add("VITS", "name length runs past the block");
            return;
        };
        let Some(name) = data.get(pos + 4..pos + 4 + name_len) else {
            report.add("VITS", "name runs past the block");
            return;
        };
        pos += 4 + name_len;
        let Some(value_len) = u32_at(pos) else {
            report.add("VITS", "value size runs past the block");
            return;
        };
        let Some(value) = data.get(pos + 4..pos + 4 + value_len) else {
            report.add("VITS", "value runs past the block");
            return;
        };
        pos += 4 + value_len;
        let name = String::from_utf8_lossy(name);
        let version = value.get(..4).map_or_else(String::new, hex);
        let types = value
            .get(4..8)
            .and_then(|b| <[u8; 4]>::try_from(b).ok())
            .map_or(0, u32::from_be_bytes);
        report.add(
            "VITS tags",
            format!("{name}: {value_len} bytes, variant version {version}, {types} types"),
        );
    }
    report.add(
        "VITS",
        if pos == data.len() {
            "records end exactly at the block end"
        } else {
            "bytes remain after the last record"
        },
    );
}

/// Reports the encoded `Bin` properties and mutation history of a library or class.
fn survey_xml(path: &Path, kind: XmlKind, report: &mut Report) {
    let Ok(bytes) = fs::read(path) else {
        report.add("failures", "unreadable XML file");
        return;
    };
    let document = match XmlDocument::parse(&bytes, kind) {
        Ok(document) => document,
        Err(error) => {
            report.add("failures", error.to_string());
            return;
        }
    };
    for name in [
        "NI.Lib.Icon",
        "NI.LVClass.FlattenedPrivateDataCTL",
        "NI.ClassItem.ConnectorPane",
    ] {
        let Ok(Some(decoded)) = document.encoded_property(name) else {
            continue;
        };
        let Ok(property) = EncodedProperty::parse(&decoded) else {
            report.add(
                "encoded properties",
                format!("{name}: envelope does not parse"),
            );
            continue;
        };
        let payload = property.payload();
        let detail = match name {
            "NI.LVClass.FlattenedPrivateDataCTL" => match Rsrc::parse(payload) {
                Ok(rsrc) => format!(
                    "RSRC {:?}, {} blocks",
                    rsrc.file_type(),
                    rsrc.blocks().count()
                ),
                Err(error) => format!("RSRC parse failed: {error}"),
            },
            "NI.ClassItem.ConnectorPane" => match Vctp::parse(payload.to_vec()) {
                Ok(vctp) => format!(
                    "type pool, {} flat, top-level {:?}",
                    vctp.flat_offsets().len(),
                    vctp.top_level()
                ),
                Err(error) => format!("type pool parse failed: {error}"),
            },
            _ => format!("{} payload bytes", payload.len()),
        };
        report.add(
            "encoded properties",
            format!(
                "{name}: version {:#010x}, header {}, {detail}",
                property.version_word(),
                hex(&property.header()[4..])
            ),
        );
    }
    if let Ok(Some(history)) = document.mutation_history_bytes() {
        let name_count = history
            .get(..4)
            .and_then(|b| <[u8; 4]>::try_from(b).ok())
            .map(u32::from_be_bytes);
        let name_len = history.get(4).map(|len| usize::from(*len));
        let path_at = name_len.map(|len| (5 + len + 1) & !1);
        let path = path_at
            .and_then(|at| history.get(at..))
            .and_then(|rest| Pth::parse_prefix(rest).ok());
        let entries = path.as_ref().and_then(|(_, used)| {
            let at = (path_at? + used + 3) & !3;
            history
                .get(at..at + 4)
                .and_then(|b| <[u8; 4]>::try_from(b).ok())
                .map(u32::from_be_bytes)
        });
        report.add(
            "mutation history header",
            format!(
                "{} bytes, name count {name_count:?}, entry count {entries:?}",
                history.len()
            ),
        );
    }
}

fn survey(path: &Path, report: &mut Report, per_file: bool) {
    match path.extension().and_then(|ext| ext.to_str()) {
        Some("lvlib") => return survey_xml(path, XmlKind::Library, report),
        Some("lvclass") => return survey_xml(path, XmlKind::Class, report),
        _ => {}
    }
    let Ok(bytes) = fs::read(path) else {
        report.add("failures", "unreadable file");
        return;
    };
    let rsrc = match Rsrc::parse(&bytes) {
        Ok(rsrc) => rsrc,
        Err(error) => {
            report.add("failures", error.to_string());
            return;
        }
    };
    let (Ok(lvsr), Ok(Some(section))) = (rsrc.lvsr(), rsrc.section(b"LVSR", 0)) else {
        report.add("failures", "no LVSR");
        return;
    };
    let Ok(version) = lvsr.version() else {
        report.add("failures", "undecodable version");
        return;
    };
    let raw = section.raw_data();
    let major = version.major;
    report.add(
        "versions",
        format!(
            "{}.{}.{} stage {} build {}",
            version.major, version.minor, version.bugfix, version.stage, version.build
        ),
    );
    report.add("LVSR length", format!("major {major}: {} bytes", raw.len()));
    report.add_bits("execFlags", lvsr.exec_flags());
    report.add_bits("viFlags2", lvsr.vi_flags2());
    report.add_bits("instrState", lvsr.instrument_state());
    report.add("execPrio", lvsr.exec_priority().to_string());
    report.add("prefExecSyst", lvsr.preferred_exec_system().to_string());
    report.add("inlineStg", format!("{:?}", lvsr.inline_storage()));
    report.add("viType", lvsr.vi_type().to_string());
    report.add("reentrancy", format!("{:?}", lvsr.reentrancy()));

    let word = |offset: usize| u32::from_be_bytes(raw[offset..offset + 4].try_into().expect("4"));
    let half = |offset: usize| u16::from_be_bytes(raw[offset..offset + 2].try_into().expect("2"));
    report.add("field0C (12)", format!("{:#010x}", word(12)));
    report.add("flags10 (16)", format!("{:#06x}", half(16)));
    report.add("window flags (18)", format!("{:#06x}", half(18)));
    report.add("buttonsHidden (20)", format!("{:#06x}", half(20)));
    report.add("frontpFlags (22)", format!("{:#06x}", half(22)));
    report.add("execState (28)", format!("{:#010x}", word(28)));
    report.add("field28/2C/30 (40)", hex(&raw[40..52]));
    report.add(
        "viSignature all zero (52)",
        raw[52..68].iter().all(|b| *b == 0).to_string(),
    );
    if raw.len() >= 96 {
        report.add("grid FP/BD (68, 72)", format!("{}/{}", word(68), word(72)));
        report.add(
            "field4C/ctrlIndStyle (76, 78)",
            format!("{}/{}", half(76), half(78)),
        );
        report.add("field50_md5 (80)", hex(&raw[80..96]));
    }
    if raw.len() >= 120 {
        report.add("libpass_md5 (96)", hex(&raw[96..112]));
        report.add(
            "field70/field74 (112, 116)",
            format!("{}/{}", word(112), word(116) as i32),
        );
    }
    if raw.len() >= 136 {
        report.add("field78_md5 (120)", hex(&raw[120..136]));
    }
    if raw.len() > 136 {
        report.add("bytes from 136", hex(&raw[136..]));
    }

    let idents: Vec<String> = rsrc
        .blocks()
        .map(|block| String::from_utf8_lossy(&block.ident()).into_owned())
        .collect();
    let heaps: Vec<&String> = idents
        .iter()
        .filter(|ident| ident.starts_with("FPH") || ident.starts_with("BDH"))
        .collect();
    report.add("heap blocks", format!("major {major}: {heaps:?}"));
    for ident in &idents {
        report.add("block counts", format!("major {major}: {ident}"));
    }
    if let Ok(Some(bdpw)) = rsrc.single_section(b"BDPW") {
        report.add(
            "BDPW length",
            format!("major {major}: {} bytes", bdpw.raw_data().len()),
        );
    }

    for block in [
        LinkBlock::Vi,
        LinkBlock::BlockDiagram,
        LinkBlock::FrontPanel,
        LinkBlock::DataSpace,
    ] {
        match rsrc.link_section(block, LinkParseMode::Tolerant) {
            Ok(Some(links)) => {
                report.add(
                    "link list identifiers",
                    format!("{block:?}: {}", String::from_utf8_lossy(&links.list_ident)),
                );
                for object in &links.objects {
                    report.add(
                        "link kinds",
                        format!("{block:?}: {}", String::from_utf8_lossy(&object.ident)),
                    );
                    report.add(
                        "link flags",
                        format!(
                            "{block:?} {}: {:#x}, {} name parts",
                            String::from_utf8_lossy(&object.ident),
                            object.flags,
                            object.qualified_name.len()
                        ),
                    );
                    let path = &object.path;
                    report.add(
                        "path encoding and kind",
                        format!(
                            "{:?} {:?} zero_length={}",
                            path.encoding, path.kind, path.zero_length
                        ),
                    );
                    if let Some(root) = path.symbolic_root() {
                        report.add("symbolic roots", String::from_utf8_lossy(root));
                    }
                    if let Some(levels) = path.relative_up_levels() {
                        report.add(
                            "relative paths: leading empty components",
                            levels.to_string(),
                        );
                    }
                }
            }
            Ok(None) => {}
            Err(error) => report.add("failures", format!("{block:?} links: {error}")),
        }
    }

    for ident in [b"ICON", b"icl4", b"icl8"] {
        if let Some(icon) = rsrc.section(ident, 0).ok().flatten() {
            let data = icon.raw_data();
            let name = String::from_utf8_lossy(ident);
            report.add("icon block sizes", format!("{name}: {} bytes", data.len()));
            if ident == b"icl8" {
                let ramp = data
                    .iter()
                    .filter(|index| (215..255).contains(*index))
                    .count();
                report.add("icl8 pixels in indices 215..254", ramp.to_string());
                report.add(
                    "icl8 pixels with index 0",
                    data.iter().filter(|i| **i == 0).count().to_string(),
                );
            }
        }
    }
    if let Some(tm80) = rsrc.section(b"TM80", 0).ok().flatten() {
        survey_type_map(&tm80, report);
    }
    if let Some(dfds) = rsrc.section(b"DFDS", 0).ok().flatten() {
        match dfds.decode(Coding::Zlib) {
            Ok(decoded) => report.add("DFDS", format!("zlib decodes to {} bytes", decoded.len())),
            Err(error) => report.add("DFDS", format!("zlib decode failed: {error}")),
        }
    }
    for block in rsrc.blocks().filter(|block| block.ident() == *b"PICC") {
        for section in block.sections() {
            let data = section.raw_data();
            let points = data.len().saturating_sub(4) / 4;
            report.add(
                "PICC",
                format!(
                    "{} bytes, header {}, {points} points, remainder {}",
                    data.len(),
                    hex(&data[..data.len().min(4)]),
                    data.len().saturating_sub(4) % 4
                ),
            );
        }
    }
    if let Ok(Some(vits)) = rsrc.single_section(b"VITS") {
        survey_tags(vits.raw_data(), report);
    }

    if let Ok(Some(vctp)) = rsrc.vctp() {
        for offset in vctp.flat_offsets() {
            let mut cursor = *offset;
            if let Ok((type_code, flags, _)) = read_td_header(vctp.raw(), &mut cursor) {
                report.add("type descriptor codes", format!("{type_code:#04x}"));
                report.add_bits("type descriptor flag bits", u32::from(flags));
            }
        }
    }

    if per_file {
        println!(
            "{} version={}.{} exec={:#010x} flags2={:#010x} state={:#010x} type={} len={} tail={}",
            path.display(),
            version.major,
            version.minor,
            lvsr.exec_flags(),
            lvsr.vi_flags2(),
            lvsr.instrument_state(),
            lvsr.vi_type(),
            raw.len(),
            hex(raw.get(136..).unwrap_or_default())
        );
    }
}

fn main() -> ExitCode {
    let mut args = env::args().skip(1);
    let Some(root) = args.next() else {
        eprintln!("usage: survey <directory> [--files] [--check]");
        return ExitCode::FAILURE;
    };
    let flags: Vec<String> = args.collect();
    let per_file = flags.iter().any(|flag| flag == "--files");
    let check = flags.iter().any(|flag| flag == "--check");
    let mut files = Vec::new();
    collect(Path::new(&root), &mut files);
    files.sort();
    let mut report = Report::default();
    for path in &files {
        survey(path, &mut report, per_file);
    }
    println!("files found: {}", files.len());
    report.print();
    if check
        && report
            .sections
            .get("failures")
            .is_some_and(|failures| !failures.is_empty())
    {
        eprintln!("survey --check: some files did not parse; see the failures section");
        return ExitCode::FAILURE;
    }
    ExitCode::SUCCESS
}
