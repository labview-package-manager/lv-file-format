//! Lists class parents and the class hierarchy found under a directory.
//!
//! Usage: `cargo run --example hierarchy -- <directory>`
//!
//! For every `.lvclass` file it reads the `Parent` items (LabVIEW 20.0 and
//! later), the current parent recorded by the mutation history, and the saved
//! class versions. A parent `URL` is resolved against the file that holds it,
//! treating the file name as a path component, so a leading `../` names a
//! sibling of the class file. Aliases such as `/<vilib>/` are not resolved.
//! Classes whose history holds fields other than plain scalars are reported as
//! unsupported rather than guessed at. The files are only read.

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::path::{Component, Path, PathBuf};
use std::process::ExitCode;

use lv_file_format::{XmlDocument, XmlKind};

#[derive(Default)]
struct ClassInfo {
    version: String,
    items: Vec<(String, Option<String>)>,
    history_parent: Option<String>,
    history_versions: Vec<String>,
    history_error: Option<String>,
    versions_unsupported: bool,
    fields: String,
}

fn collect(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("lvclass") {
            found.push(path);
        }
    }
}

/// Resolves a `URL` against the file that holds it, file name included.
fn resolve(file: &Path, url: &str) -> Option<PathBuf> {
    if url.starts_with('/') {
        return None;
    }
    let mut path = file.to_path_buf();
    for part in url.split('/') {
        match part {
            "" | "." => {}
            ".." => {
                path.pop();
            }
            name => path.push(name),
        }
    }
    Some(normalize(&path))
}

fn normalize(path: &Path) -> PathBuf {
    let mut out = PathBuf::new();
    for component in path.components() {
        match component {
            Component::ParentDir => {
                out.pop();
            }
            other => out.push(other.as_os_str()),
        }
    }
    out
}

fn text(parts: &[Vec<u8>]) -> String {
    parts
        .iter()
        .map(|part| String::from_utf8_lossy(part).into_owned())
        .collect::<Vec<_>>()
        .join(":")
}

fn read(path: &Path) -> Result<ClassInfo, String> {
    let bytes = fs::read(path).map_err(|error| error.to_string())?;
    let document = XmlDocument::parse(&bytes, XmlKind::Class).map_err(|error| error.to_string())?;
    let class = document.class().map_err(|error| error.to_string())?;
    let hierarchy = class.hierarchy();
    let mut info = ClassInfo {
        version: format!("{}.{}", class.version().major, class.version().minor),
        items: hierarchy
            .parent_items()
            .into_iter()
            .map(|item| (item.name, item.url))
            .collect(),
        ..ClassInfo::default()
    };
    info.fields = match class.private_data().fields() {
        Ok(Some(fields)) => fields
            .iter()
            .map(|field| {
                format!(
                    "{}:{:#04x}",
                    String::from_utf8_lossy(&field.label),
                    field.type_code
                )
            })
            .collect::<Vec<_>>()
            .join(", "),
        Ok(None) => "no private data".to_owned(),
        Err(error) => format!("unreadable ({error})"),
    };
    match hierarchy.current_parent() {
        Ok(parent) => info.history_parent = parent.map(|parent| text(&parent.name)),
        Err(error) => info.history_error = Some(error.to_string()),
    }
    match hierarchy.history() {
        Ok(Some(history)) => {
            info.history_versions = history
                .entries
                .iter()
                .map(|entry| {
                    let [a, b, c, d] = entry.version;
                    format!("{a}.{b}.{c}.{d}")
                })
                .collect();
        }
        Ok(None) => {}
        Err(_) => info.versions_unsupported = true,
    }
    Ok(info)
}

fn print_tree(
    path: &Path,
    children: &BTreeMap<PathBuf, Vec<PathBuf>>,
    depth: usize,
    seen: &mut Vec<PathBuf>,
) {
    let name = path
        .file_name()
        .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
    println!("{}{name}", "  ".repeat(depth));
    if seen.contains(&path.to_path_buf()) {
        return;
    }
    seen.push(path.to_path_buf());
    for child in children.get(path).into_iter().flatten() {
        print_tree(child, children, depth + 1, seen);
    }
}

fn main() -> ExitCode {
    let Some(root) = env::args().nth(1) else {
        eprintln!("usage: hierarchy <directory>");
        return ExitCode::FAILURE;
    };
    let mut files = Vec::new();
    collect(Path::new(&root), &mut files);
    files.sort();
    let mut parents_of: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    let mut children: BTreeMap<PathBuf, Vec<PathBuf>> = BTreeMap::new();
    let known: Vec<PathBuf> = files.iter().map(|file| normalize(file)).collect();
    let (mut history_ok, mut history_failed, mut disagreements) = (0, 0, 0);
    for file in &files {
        let key = normalize(file);
        let info = match read(file) {
            Ok(info) => info,
            Err(error) => {
                println!("{}: unreadable: {error}", file.display());
                continue;
            }
        };
        println!("{} (LabVIEW {})", file.display(), info.version);
        for (name, url) in &info.items {
            let target = url.as_deref().and_then(|url| resolve(file, url));
            let found = target.as_ref().is_some_and(|target| known.contains(target));
            println!(
                "  parent item {name}  url {}  -> {}",
                url.as_deref().unwrap_or("-"),
                match (&target, found) {
                    (Some(target), true) => target.display().to_string(),
                    (Some(_), false) => "not among the scanned classes".to_owned(),
                    (None, _) => "alias or unresolved".to_owned(),
                }
            );
            if let (Some(target), true) = (target, found) {
                parents_of
                    .entry(key.clone())
                    .or_default()
                    .push(target.clone());
                children.entry(target).or_default().push(key.clone());
            }
        }
        println!("  fields: {}", info.fields);
        match (&info.history_parent, &info.history_error) {
            (Some(parent), _) => {
                history_ok += 1;
                let versions = if info.versions_unsupported {
                    "not listed (non-scalar fields)".to_owned()
                } else {
                    info.history_versions.join(", ")
                };
                println!("  history: versions {versions}, current parent {parent}");
                let listed: Vec<&str> = info.items.iter().map(|(name, _)| name.as_str()).collect();
                let root = parent == "LabVIEW Object";
                if !listed.is_empty() && !listed.contains(&parent.as_str()) && !root {
                    disagreements += 1;
                    println!("  note: history parent is not among the parent items");
                }
                if listed.is_empty() && !root {
                    println!("  note: parent {parent} recorded only in the history");
                }
            }
            (None, Some(error)) => {
                history_failed += 1;
                println!("  history: unsupported or unreadable: {error}");
            }
            (None, None) => println!("  history: none"),
        }
    }
    println!("\nHierarchy of the scanned classes (parents resolved by URL):");
    let mut roots: Vec<&PathBuf> = known
        .iter()
        .filter(|key| !parents_of.contains_key(*key))
        .collect();
    roots.sort();
    let mut seen = Vec::new();
    for root in roots {
        if children.contains_key(root) {
            print_tree(root, &children, 0, &mut seen);
        }
    }
    println!(
        "\nhistories read: {history_ok}, failed: {history_failed}, parent disagreements: {disagreements}"
    );
    ExitCode::SUCCESS
}
