use serde_json::Value;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn install(root: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_grite"))
        .current_dir(root)
        .env("HOME", root.join("home"))
        .args(["--json", "install-skill"])
        .args(args)
        .output()
        .unwrap()
}

fn check(output: Output, path: &Path, action: &str) {
    assert!(output.status.success(), "{output:?}");
    let json: Value = serde_json::from_slice(&output.stdout).unwrap();
    assert_eq!(json["data"]["action"], action);
    let reported = Path::new(json["data"]["path"].as_str().unwrap());
    assert_eq!(
        reported.canonicalize().unwrap(),
        path.canonicalize().unwrap()
    );
    let content = fs::read_to_string(path).unwrap();
    assert!(content.starts_with("---\nname: grite\ndescription: "));
    assert!(!content.contains("version: 0.3.0"));
}

#[test]
fn local_install_requires_force_to_replace_skill() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    assert!(Command::new("git")
        .args(["init", "-q"])
        .current_dir(root)
        .status()
        .unwrap()
        .success());
    let path = root.join(".claude/skills/grite/SKILL.md");
    check(install(root, &[]), &path, "created");
    fs::write(&path, "custom").unwrap();
    assert_eq!(install(root, &[]).status.code(), Some(4));
    assert_eq!(fs::read_to_string(&path).unwrap(), "custom");
    check(install(root, &["--force"]), &path, "updated");
}

#[test]
fn global_install_migrates_flat_file_only_after_success() {
    let tmp = tempfile::tempdir().unwrap();
    let root = tmp.path();
    let skills = root.join("home/.claude/skills");
    let legacy = skills.join("grite.md");
    let path = skills.join("grite/SKILL.md");
    fs::create_dir_all(&skills).unwrap();
    fs::write(&legacy, "old").unwrap();
    check(install(root, &["--global"]), &path, "migrated");
    assert!(!legacy.exists());
    let backup = fs::read_dir(&skills)
        .unwrap()
        .map(|entry| entry.unwrap().path())
        .find(|path| path.extension().is_some_and(|ext| ext == "bak"))
        .unwrap();
    assert_eq!(fs::read_to_string(&backup).unwrap(), "old");
    fs::write(&legacy, "another copy").unwrap();
    assert_eq!(install(root, &["--global"]).status.code(), Some(4));
    assert_eq!(fs::read_to_string(&legacy).unwrap(), "another copy");
    check(install(root, &["--global", "--force"]), &path, "migrated");
    assert!(!legacy.exists());
    assert_eq!(fs::read_to_string(&backup).unwrap(), "old");
}
