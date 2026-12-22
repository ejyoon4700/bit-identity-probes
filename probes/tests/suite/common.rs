//! What the test modules of this binary share.

use std::fs;
use std::io;
use std::path::{Path, PathBuf};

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

/// The first line in which a result differs from the kept text, by its number and both texts; none
/// where the two are the same whole.
pub(crate) fn first_difference(result: &str, kept: &str) -> Option<String> {
    let mut found = result.split('\n');
    let mut expected = kept.split('\n');
    let mut number = 0;
    loop {
        number += 1;
        match (expected.next(), found.next()) {
            (None, None) => return None,
            (kept_line, found_line) if kept_line == found_line => {}
            (kept_line, found_line) => {
                return Some(format!(
                    "line {number}: kept {kept_line:?}, found {found_line:?}"
                ));
            }
        }
    }
}

/// The folder of the build's output that this package's tests write into, by what is written.
fn run_folder(kind: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(env!("CARGO_PKG_NAME"))
        .join(kind)
}
