use std::path::{Path, PathBuf};

pub const LINKS: [&str; 2] = [".claude/skills/pragma", ".agents/skills/pragma"];
const SOURCE: &str = ".pragma/docs";

pub fn install(root: &Path) -> Vec<String> {
    let source = root.join(SOURCE);
    if !source.join("SKILL.md").is_file() {
        return Vec::new();
    }
    LINKS.iter().filter_map(|rel| ensure(root, rel, &source).err()).collect()
}

pub fn ignore(root: &Path) -> Result<bool, String> {
    let path = root.join(".gitignore");
    let mut text = std::fs::read_to_string(&path).unwrap_or_default();
    let listed = |rel: &str| text.lines().any(|line| line.trim().trim_start_matches('/') == rel);
    let missing: Vec<&str> = LINKS.iter().copied().filter(|rel| !listed(rel)).collect();
    if missing.is_empty() {
        return Ok(false);
    }
    if !text.is_empty() && !text.ends_with('\n') {
        text.push('\n');
    }
    for rel in missing {
        text.push_str(&format!("/{rel}\n"));
    }
    std::fs::write(&path, text).map_err(|e| format!("cannot write '{}': {e}", path.display()))?;
    Ok(true)
}

fn ensure(root: &Path, rel: &str, source: &Path) -> Result<(), String> {
    let link = root.join(rel);
    let fail = |e: std::io::Error| format!("cannot install the pragma skill at '{rel}': {e}");
    match std::fs::symlink_metadata(&link) {
        Err(_) => {}
        Ok(meta) if meta.file_type().is_symlink() => {
            if same_dir(&link, source) {
                return Ok(());
            }
            std::fs::remove_file(&link).or_else(|_| std::fs::remove_dir(&link)).map_err(fail)?;
        }
        Ok(meta) if meta.is_file() && std::fs::read_to_string(&link).is_ok_and(|text| text.trim().replace('\\', "/").ends_with(SOURCE)) => {
            std::fs::remove_file(&link).map_err(fail)?;
        }
        Ok(meta) if meta.is_dir() && is_copy(&link) => {
            if copy_is_current(&link, source) {
                return Ok(());
            }
            std::fs::remove_dir_all(&link).map_err(fail)?;
        }
        Ok(_) => return Err(format!("'{rel}' exists and is not the pragma skill; remove it so pragma can link it to {SOURCE}/")),
    }
    if let Some(parent) = link.parent() {
        std::fs::create_dir_all(parent).map_err(fail)?;
    }
    let target: PathBuf = ["..", "..", ".pragma", "docs"].iter().collect();
    if link_dir(&target, source, &link).is_ok() {
        return Ok(());
    }
    copy(source, &link).map_err(fail)
}

fn same_dir(link: &Path, source: &Path) -> bool {
    matches!((std::fs::canonicalize(link), std::fs::canonicalize(source)), (Ok(a), Ok(b)) if a == b)
}

fn file_names(dir: &Path) -> Option<Vec<String>> {
    let mut names = Vec::new();
    for entry in std::fs::read_dir(dir).ok()?.flatten() {
        if !entry.file_type().ok()?.is_file() {
            return None;
        }
        names.push(entry.file_name().to_string_lossy().into_owned());
    }
    names.sort();
    Some(names)
}

fn is_copy(dir: &Path) -> bool {
    let Some(names) = file_names(dir) else { return false };
    names.iter().any(|name| name == "SKILL.md") && names.iter().all(|name| name.ends_with(".md"))
        && std::fs::read_to_string(dir.join("SKILL.md")).is_ok_and(|text| text.lines().nth(1) == Some("name: pragma"))
}

fn copy_is_current(dir: &Path, source: &Path) -> bool {
    let (Some(names), Some(expected)) = (file_names(dir), file_names(source)) else { return false };
    names == expected && names.iter().all(|name| std::fs::read(dir.join(name)).ok() == std::fs::read(source.join(name)).ok())
}

fn copy(source: &Path, dir: &Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for name in file_names(source).unwrap_or_default() {
        std::fs::copy(source.join(&name), dir.join(&name))?;
    }
    Ok(())
}

#[cfg(unix)]
fn link_dir(target: &Path, _source: &Path, link: &Path) -> std::io::Result<()> {
    std::os::unix::fs::symlink(target, link)
}

#[cfg(windows)]
fn link_dir(target: &Path, source: &Path, link: &Path) -> std::io::Result<()> {
    if std::os::windows::fs::symlink_dir(target, link).is_ok() {
        return Ok(());
    }
    let absolute = std::fs::canonicalize(source)?;
    let absolute = absolute.to_string_lossy().into_owned();
    let status = std::process::Command::new("cmd")
        .args(["/C", "mklink", "/J"])
        .arg(link)
        .arg(absolute.strip_prefix(r"\\?\").unwrap_or(absolute.as_str()))
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()?;
    if status.success() { Ok(()) } else { Err(std::io::Error::other("mklink /J failed")) }
}

#[cfg(not(any(unix, windows)))]
fn link_dir(_target: &Path, _source: &Path, _link: &Path) -> std::io::Result<()> {
    Err(std::io::ErrorKind::Unsupported.into())
}
