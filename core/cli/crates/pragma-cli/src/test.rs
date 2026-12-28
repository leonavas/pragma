use crate::layout::TEST_OUT;
use std::path::{Path, PathBuf};
use std::process::Command;

const RUNTIME: &str = "./.pragma/server";

pub fn files(root: &Path, filters: &[String]) -> Vec<PathBuf> {
    let mut found = Vec::new();
    crate::walk_files(&root.join("tests"), &mut found);
    let mut found: Vec<PathBuf> = found.into_iter().filter_map(|f| f.strip_prefix(root).ok().map(Path::to_path_buf)).collect();
    found.retain(|f| {
        let name = f.to_string_lossy().replace('\\', "/");
        name.ends_with(".test.js") && (filters.is_empty() || filters.iter().any(|part| name.contains(part.as_str())))
    });
    found.sort();
    found
}

pub fn run(root: &Path, files: &[PathBuf], json: bool) -> Result<i32, String> {
    let out = root.join(TEST_OUT);
    let mut node = Command::new("node");
    node.current_dir(root).env("PRAGMA_TEST_OUT", &out).env("NODE_NO_WARNINGS", "1").arg("--test").arg(format!("--import={RUNTIME}/test-setup.mjs"));
    if json {
        node.arg(format!("--test-reporter={RUNTIME}/test-reporter.mjs")).arg("--test-reporter-destination=stdout");
    }
    let status = node.args(files).status().map_err(|e| format!("cannot start `node --test`: {e} (is Node >= 22.15 installed?)"))?;
    Ok(if status.success() { 0 } else { 1 })
}
