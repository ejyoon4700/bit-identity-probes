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

/// The folder of the build's output that this package's tests write into, by what is written.
fn run_folder(kind: &str) -> PathBuf {
    Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join(env!("CARGO_PKG_NAME"))
        .join(kind)
}
