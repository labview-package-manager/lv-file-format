//! Lists the members of every library under a directory.
//!
//! Usage: `cargo run --example library -- <directory>`
//!
//! Prints each `.lvlib` file's version, friends and member items with their
//! folders and effective scope. Folder scope is inherited by the items beneath
//! it. Files are only read.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::ExitCode;

use lv_file_format::{LibraryItemKind, XmlDocument, XmlKind};

fn collect(dir: &Path, found: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            collect(&path, found);
        } else if path.extension().and_then(|ext| ext.to_str()) == Some("lvlib") {
            found.push(path);
        }
    }
}

fn main() -> ExitCode {
    let Some(root) = env::args().nth(1) else {
        eprintln!("usage: library <directory>");
        return ExitCode::FAILURE;
    };
    let mut files = Vec::new();
    collect(Path::new(&root), &mut files);
    files.sort();
    let mut failures = 0;
    for file in &files {
        let result = fs::read(file)
            .map_err(|error| error.to_string())
            .and_then(|bytes| {
                let document = XmlDocument::parse(&bytes, XmlKind::Library)
                    .map_err(|error| error.to_string())?;
                let library = document.library().map_err(|error| error.to_string())?;
                println!(
                    "{} (LabVIEW {}.{}, library version {})",
                    file.display(),
                    library.version().major,
                    library.version().minor,
                    library
                        .metadata()
                        .library_version()
                        .ok()
                        .flatten()
                        .unwrap_or_default()
                );
                for friend in library.members().friends() {
                    println!(
                        "  friend {} {}",
                        if friend.is_vi { "VI" } else { "library" },
                        friend.name
                    );
                }
                for item in library
                    .members()
                    .items()
                    .map_err(|error| error.to_string())?
                {
                    let kind = match &item.kind {
                        LibraryItemKind::Vi => "VI",
                        LibraryItemKind::Folder => "folder",
                        LibraryItemKind::Class => "class",
                        LibraryItemKind::Document => "document",
                        LibraryItemKind::Other(other) => other,
                    };
                    println!(
                        "  {}{} [{kind}] scope {:?}{}",
                        "  ".repeat(item.folders.len()),
                        item.name,
                        item.effective_scope,
                        if item.scope.is_some() { " (own)" } else { "" }
                    );
                }
                Ok(())
            });
        if let Err(error) = result {
            failures += 1;
            println!("{}: {error}", file.display());
        }
    }
    println!("\nlibraries: {}, failed: {failures}", files.len());
    ExitCode::SUCCESS
}
