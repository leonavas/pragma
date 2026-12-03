use pragma_cli::new::create;
use pragma_cli::skill::{ignore, install, LINKS};
use std::fs;
use std::path::Path;

fn app() -> tempfile::TempDir {
    let tmp = tempfile::tempdir().unwrap();
    create(tmp.path()).unwrap();
    tmp
}

fn skill(root: &Path, rel: &str) -> String {
    fs::read_to_string(root.join(rel).join("SKILL.md")).unwrap()
}

#[test]
fn links_both_skill_folders_to_the_docs() {
    let tmp = app();
    assert!(install(tmp.path()).is_empty());
    let source = fs::read_to_string(tmp.path().join(".pragma/docs/SKILL.md")).unwrap();
    assert!(source.starts_with("---\nname: pragma\n"));
    for rel in LINKS {
        assert!(fs::symlink_metadata(tmp.path().join(rel)).unwrap().file_type().is_symlink(), "{rel}");
        assert_eq!(skill(tmp.path(), rel), source);
        assert!(tmp.path().join(rel).join("state.md").is_file());
    }
    assert!(install(tmp.path()).is_empty(), "a second run keeps the links");
}

#[test]
fn replaces_a_link_checked_out_as_text_and_refreshes_an_old_copy() {
    let tmp = app();
    let [claude, agents] = LINKS.map(|rel| tmp.path().join(rel));
    fs::create_dir_all(claude.parent().unwrap()).unwrap();
    fs::write(&claude, "../../.pragma/docs").unwrap();
    fs::create_dir_all(&agents).unwrap();
    fs::write(agents.join("SKILL.md"), "---\nname: pragma\n---\nold\n").unwrap();
    fs::write(agents.join("gone.md"), "old").unwrap();

    assert!(install(tmp.path()).is_empty());
    assert!(fs::symlink_metadata(&claude).unwrap().file_type().is_symlink());
    assert!(fs::symlink_metadata(&agents).unwrap().file_type().is_symlink());
    assert!(!agents.join("gone.md").exists());
}

#[test]
fn keeps_a_folder_that_is_not_the_pragma_skill() {
    let tmp = app();
    let mine = tmp.path().join(LINKS[0]);
    fs::create_dir_all(&mine).unwrap();
    fs::write(mine.join("SKILL.md"), "---\nname: mine\n---\n").unwrap();

    let problems = install(tmp.path());
    assert_eq!(problems.len(), 1, "{problems:?}");
    assert!(problems[0].contains(LINKS[0]));
    assert_eq!(skill(tmp.path(), LINKS[0]), "---\nname: mine\n---\n");
}

#[test]
fn does_nothing_without_the_skill_file() {
    let tmp = tempfile::tempdir().unwrap();
    assert!(install(tmp.path()).is_empty());
    assert!(!tmp.path().join(".claude").exists());
}

#[test]
fn adds_only_the_missing_gitignore_lines() {
    let tmp = tempfile::tempdir().unwrap();
    let path = tmp.path().join(".gitignore");
    fs::write(&path, "dist/\n.claude/skills/pragma").unwrap();
    assert!(ignore(tmp.path()).unwrap());
    assert_eq!(fs::read_to_string(&path).unwrap(), "dist/\n.claude/skills/pragma\n/.agents/skills/pragma\n");
    assert!(!ignore(tmp.path()).unwrap());

    let starter = app();
    assert!(!ignore(starter.path()).unwrap(), "the starter .gitignore already lists the links");
}
