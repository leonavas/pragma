use pragma_cli::new::create;
use std::fs;
use std::path::Path;
use std::process::{Command, Output};

fn pragma(app: &Path, args: &[&str]) -> Output {
    Command::new(env!("CARGO_BIN_EXE_pragma")).args(args).current_dir(app).output().unwrap()
}

#[test]
fn template_literal_import_builds_like_a_quoted_one() {
    let tmp = tempfile::tempdir().unwrap();
    let app = tmp.path();
    create(app).unwrap();
    fs::write(app.join("utils/lazy.js"), "export const value = 2\n").unwrap();
    fs::create_dir_all(app.join("routes/lazy")).unwrap();
    let page = "<script>\n  let total = 0\n\n  async function loadLazy() {\n    const lazy = await import(`../../utils/lazy.js`)\n    total = lazy.value\n  }\n</script>\n\n<title>Lazy</title>\n\n<h1>Lazy {$total}</h1>\n<button type=\"button\" @click=\"loadLazy\">Load</button>\n";
    fs::write(app.join("routes/lazy/index.html"), page).unwrap();

    let check = pragma(app, &["check", "--strict"]);
    assert_eq!(check.status.code(), Some(0), "{}", String::from_utf8_lossy(&check.stderr));
    let build = pragma(app, &["build"]);
    assert_eq!(build.status.code(), Some(0), "{}", String::from_utf8_lossy(&build.stderr));
    let chunks: Vec<String> = fs::read_dir(app.join("dist/client/assets/chunks")).unwrap().flatten().map(|e| e.file_name().to_string_lossy().into_owned()).collect();
    assert!(chunks.iter().any(|name| name.starts_with("lazy-") && name.ends_with(".js")), "{chunks:?}");
}

#[cfg(target_os = "linux")]
#[test]
fn redirected_stdout_has_no_color_when_stderr_is_a_terminal() {
    let tmp = tempfile::tempdir().unwrap();
    let app = tmp.path();
    create(app).unwrap();
    let command = format!("'{}' build > out.txt", env!("CARGO_BIN_EXE_pragma"));
    let Ok(status) = Command::new("script").args(["-qec", &command, "/dev/null"]).current_dir(app).status() else {
        eprintln!("skipped: needs `script` (util-linux) to give stderr a terminal");
        return;
    };
    assert!(status.success());
    let stdout = fs::read_to_string(app.join("out.txt")).unwrap();
    assert!(stdout.contains("dist/ built in"), "{stdout}");
    assert!(!stdout.contains('\x1b'), "{stdout:?}");
}

#[cfg(unix)]
#[test]
fn a_build_that_cannot_write_its_output_fails() {
    use std::os::unix::fs::PermissionsExt;
    let tmp = tempfile::tempdir().unwrap();
    let app = tmp.path();
    create(app).unwrap();
    assert_eq!(pragma(app, &["build"]).status.code(), Some(0));
    let client = app.join("dist/client");
    let index = client.join("index.html");
    let mode = |m: u32| {
        fs::set_permissions(&index, fs::Permissions::from_mode(m & 0o666)).unwrap();
        fs::set_permissions(&client, fs::Permissions::from_mode(m)).unwrap();
    };
    mode(0o555);
    if fs::write(client.join("probe"), "").is_ok() {
        mode(0o755);
        eprintln!("skipped: this user can write to a read-only folder");
        return;
    }
    let page = fs::read_to_string(app.join("routes/index.html")).unwrap();
    fs::write(app.join("routes/index.html"), page.replace("</h1>", " changed</h1>")).unwrap();
    let out = pragma(app, &["build"]);
    mode(0o755);
    let stderr = String::from_utf8_lossy(&out.stderr);
    let stdout = String::from_utf8_lossy(&out.stdout);
    assert_eq!(out.status.code(), Some(1), "{stdout}\n{stderr}");
    assert!(stderr.contains("dist/client/index.html") && stderr.contains("error [app/output] cannot write"), "{stderr}");
    assert!(!stdout.contains("built in"), "{stdout}");
}

#[test]
fn check_and_build_json_output() {
    let tmp = tempfile::tempdir().unwrap();
    let app = tmp.path();
    create(app).unwrap();

    let ok_check = pragma(app, &["check", "--strict", "--json"]);
    assert_eq!(ok_check.status.code(), Some(0), "{}", String::from_utf8_lossy(&ok_check.stderr));
    let parsed: serde_json::Value = serde_json::from_slice(&ok_check.stdout).unwrap();
    assert_eq!(parsed["ok"], true);
    assert_eq!(parsed["errors"], 0);
    assert_eq!(parsed["warnings"], 0);
    assert!(parsed["diagnostics"].as_array().unwrap().is_empty());

    let ok_build = pragma(app, &["build", "--explain", "/", "--json"]);
    assert_eq!(ok_build.status.code(), Some(0), "{}", String::from_utf8_lossy(&ok_build.stderr));
    let parsed_build: serde_json::Value = serde_json::from_slice(&ok_build.stdout).unwrap();
    assert_eq!(parsed_build["ok"], true);
    assert!(parsed_build["duration_ms"].is_u64());
    let pages = parsed_build["pages"].as_array().unwrap();
    assert_eq!(pages.len(), 1);
    assert_eq!(pages[0]["pattern"], "/");
    assert!(pages[0]["js_gzip_bytes"].is_u64());
    assert!(pages[0]["chunks"].is_array());
    assert!(pages[0]["pulls"].is_array());

    let no_route = pragma(app, &["build", "--explain", "/nope", "--json"]);
    assert_eq!(no_route.status.code(), Some(1));
    let no_route_json: serde_json::Value = serde_json::from_slice(&no_route.stdout).unwrap();
    assert_eq!(no_route_json["ok"], false);
    assert!(no_route_json["error"].as_str().unwrap().contains("/nope"), "{no_route_json}");

    fs::write(app.join("routes/index.html"), "<title>Home</title>\n<img src=\"/hero.png\">\n").unwrap();
    let warn_check = pragma(app, &["check", "--json"]);
    assert_eq!(warn_check.status.code(), Some(0));
    let warn_json: serde_json::Value = serde_json::from_slice(&warn_check.stdout).unwrap();
    assert_eq!(warn_json["ok"], true);
    assert!(warn_json["warnings"].as_u64().unwrap() >= 1);

    let strict_check = pragma(app, &["check", "--strict", "--json"]);
    assert_eq!(strict_check.status.code(), Some(1));
    let strict_json: serde_json::Value = serde_json::from_slice(&strict_check.stdout).unwrap();
    assert_eq!(strict_json["ok"], false);
    assert!(strict_json["errors"].as_u64().unwrap() >= 1);
}
