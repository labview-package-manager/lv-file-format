//! Decodes every `.mnu` file below a directory and reports failures.
//!
//! Usage: `cargo run --example menu -- <directory>`. Files that are not `LMNU`
//! resources are counted separately, not as failures.

use lv_file_format::{Error, Rsrc};
use std::path::{Path, PathBuf};
use std::{env, fs};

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
            .is_some_and(|extension| extension.eq_ignore_ascii_case("mnu"))
        {
            found.push(path);
        }
    }
}

fn read(bytes: &[u8]) -> Result<(), Error> {
    let rsrc = Rsrc::parse(bytes)?;
    let menu = rsrc.menu()?;
    for index in menu.indices() {
        menu.items(index)?;
        menu.paths(index)?;
    }
    Ok(())
}

fn main() {
    let Some(root) = env::args().nth(1) else {
        eprintln!("usage: menu <directory>");
        return;
    };
    let mut files = Vec::new();
    collect(Path::new(&root), &mut files);
    files.sort();
    let (mut decoded, mut other, mut failed) = (0, 0, 0);
    for path in &files {
        let bytes = fs::read(path).expect("readable file");
        match read(&bytes) {
            Ok(()) => decoded += 1,
            Err(Error::Unsupported(_)) => {
                other += 1;
                println!("unsupported {}", path.display());
            }
            Err(error) => {
                failed += 1;
                println!("{}: {error}", path.display());
            }
        }
    }
    println!(
        "files {}: decoded {decoded}, unsupported {other}, failed {failed}",
        files.len()
    );
}
