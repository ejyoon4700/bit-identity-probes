//! What the test modules of this binary share.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

/// How many of the lines that differ are written out.
const SHOWN: usize = 10;

/// Reads a kept result of `tests/kept/`, having written `result` under the same name into the
/// build's folder for whoever reads a difference.
pub(crate) fn kept(name: &str, result: &str) -> io::Result<String> {
    let run = run_folder("kept");
    fs::create_dir_all(&run)?;
    fs::write(run.join(name), result)?;
    let path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests")
        .join("kept")
        .join(name);
    fs::read_to_string(path)
}

/// The lines in which a result differs from the kept text, compared place by place: how many they
/// are, then the first of them, each with its number and both texts; empty where the two are the
/// same whole.
pub(crate) fn differences(result: &str, kept: &str) -> String {
    let mut found = result.split('\n');
    let mut expected = kept.split('\n');
    let mut count = 0;
    let mut shown = String::new();
    for number in 1.. {
        let (kept_line, found_line) = (expected.next(), found.next());
        if kept_line.is_none() && found_line.is_none() {
            break;
        }
        if kept_line != found_line {
            count += 1;
            if count <= SHOWN {
                shown.push_str(&format!(
                    "\nline {number}: kept {kept_line:?}, found {found_line:?}"
                ));
            }
        }
    }
    if count == 0 {
        return shown;
    }
    format!("{count} lines differ, the first of them:{shown}")
}

/// The folder of the build's output that this package's tests write into, by what is written.
fn run_folder(kind: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(env!("CARGO_PKG_NAME"))
        .join(kind)
}
