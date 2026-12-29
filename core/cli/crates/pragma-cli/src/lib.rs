mod dev;
mod layout;
pub mod new;
mod node;
mod report;
pub mod self_update;
pub mod server;
pub mod skill;
mod test;
pub mod upgrade;

use report::{print_diagnostics, print_summary};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::time::Instant;
use pragma_compiler::layout::{CLIENT, DIST, NODE_ENTRY};

const HELP: &str = "pragma — a small, opinionated framework

usage:
  pragma new <dir>                              create an app in <dir> (warns and keeps existing files if not empty)
  pragma dev [--port 5180] [--host 127.0.0.1]   dev server with live reload
             [--cf]                             (--cf: .server.js gets the root wrangler.jsonc bindings)
  pragma build [--allow-outdated-core]          build dist/ for production (stops if .pragma/ is outdated)
               [--explain [route]] [--json]     (--explain: what pulled each JS module; --json: machine-readable output)
  pragma check [--strict] [--json]              check HTML, CSS and JS (--strict: warnings become errors; --json: JSON output)
  pragma test [filter] [--json]                 build the app and run tests/**/*.test.js (load, actions, endpoints)
  pragma serve [--port 3000] [--host 127.0.0.1] serve dist/ as in production
  pragma upgrade                                update .pragma/ (runtime, docs, base.css) to this version
                                                and link the pragma skill (.claude/skills, .agents/skills)
  pragma self-update [version|dev]              update the pragma CLI binary from GitHub Releases (dev: latest dev branch build)

options:
  -h, --help          show this help
  -v, -V, --version   show the version";

pub fn run(args: Vec<String>) -> i32 {
    let wants_help = args.iter().any(|a| a == "-h" || a == "--help");
    let Some((command, rest)) = args.split_first().filter(|(command, _)| *command != "help" && !wants_help) else {
        println!("{HELP}");
        return 0;
    };
    let result = match command.as_str() {
        "-v" | "-V" | "--version" => {
            println!("pragma {}", env!("CARGO_PKG_VERSION"));
            Ok(0)
        }
        "new" => cmd_new(rest),
        "dev" => cmd_dev(rest),
        "build" => cmd_build(rest),
        "check" => cmd_check(rest),
        "serve" => cmd_serve(rest),
        "test" => cmd_test(rest),
        "upgrade" => cmd_upgrade(rest),
        "self-update" => cmd_self_update(rest),
        other => Err(format!("unknown command '{other}'; see `pragma --help`")),
    };
    result.unwrap_or_else(|message| {
        eprintln!("{} {message}", report::err().red("error:"));
        1
    })
}

struct Args {
    positional: Vec<String>,
    options: HashMap<String, String>,
    flags: Vec<String>,
}

impl Args {
    fn flag(&self, name: &str) -> bool {
        self.flags.iter().any(|f| f == name)
    }

    fn port(&self, default: u16) -> Result<u16, String> {
        self.options.get("port").map_or(Ok(default), |p| p.parse().map_err(|_| format!("invalid port: '{p}'")))
    }

    fn host(&self) -> String {
        self.options.get("host").cloned().unwrap_or_else(|| "127.0.0.1".into())
    }
}

fn parse(args: &[String], valued: &[&str], flags: &[&str]) -> Result<Args, String> {
    let mut out = Args { positional: Vec::new(), options: HashMap::new(), flags: Vec::new() };
    let is_flag = |arg: &String| arg.strip_prefix("--").is_some_and(|name| flags.contains(&name));
    out.flags = args.iter().filter(|a| is_flag(a)).map(|a| a[2..].to_string()).collect();
    let mut it = args.iter().filter(|a| !is_flag(a));
    while let Some(arg) = it.next() {
        let Some(option) = arg.strip_prefix("--") else {
            if arg.starts_with('-') && arg.len() > 1 {
                return Err(format!("unknown option '{arg}'"));
            }
            out.positional.push(arg.clone());
            continue;
        };
        let (name, value) = match option.split_once('=') {
            Some((n, v)) => (n.to_owned(), v.to_owned()),
            None => (option.to_owned(), it.next().cloned().ok_or_else(|| format!("missing value for '--{option}'"))?),
        };
        if !valued.contains(&name.as_str()) {
            return Err(format!("unknown option '--{name}'"));
        }
        out.options.insert(name, value);
    }
    Ok(out)
}

fn parse_options(args: &[String], valued: &[&str], flags: &[&str]) -> Result<Args, String> {
    let args = parse(args, valued, flags)?;
    no_positional(&args)?;
    Ok(args)
}

fn no_positional(args: &Args) -> Result<(), String> {
    match args.positional.first() {
        Some(extra) => Err(format!("unexpected argument '{extra}'")),
        None => Ok(()),
    }
}

fn current_dir() -> Result<PathBuf, String> {
    std::env::current_dir().map_err(|e| format!("cannot access current directory: {e}"))
}

fn app_root() -> Result<PathBuf, String> {
    let root = current_dir()?;
    if !root.join("pragma.json").is_file() {
        return Err("pragma.json not found; run the command from the root of a pragma app".into());
    }
    Ok(root)
}

fn runtime() -> Result<tokio::runtime::Runtime, String> {
    tokio::runtime::Runtime::new().map_err(|e| format!("failed to start the async runtime: {e}"))
}

fn cmd_new(args: &[String]) -> Result<i32, String> {
    let args = parse(args, &[], &[])?;
    let [dir] = args.positional.as_slice() else {
        return Err("usage: pragma new <dir>".into());
    };
    let created = new::create(Path::new(dir))?;
    install_skill(Path::new(dir));
    skill::ignore(Path::new(dir))?;
    if created.non_empty {
        let kept = if created.skipped > 0 { format!(" ({} kept)", created.skipped) } else { String::new() };
        eprintln!("{} directory '{dir}' is not empty; existing files were not overwritten{kept}", report::err().yellow("warning:"));
    }
    let cd = if dir == "." { String::new() } else { format!("  cd {dir}\n") };
    println!("app created in {dir} ({} files)\n\n{cd}  pragma dev", created.written);
    Ok(0)
}

fn cmd_dev(args: &[String]) -> Result<i32, String> {
    let args = parse_options(args, &["port", "host"], &["cf"])?;
    let port = args.port(5180)?;
    let root = app_root()?;
    install_skill(&root);
    if let Some(warning) = upgrade::outdated(&root) {
        print_diagnostics(&root, &[warning]);
        eprintln!("{} pages may fail to render with an old .pragma/ (e.g. SSR \"unknown op\"); run `pragma upgrade`\n", report::err().yellow("warning:"));
    }
    let cf_config = if args.flag("cf") { Some(node::cloudflare_config(&root)?) } else { None };
    Ok(runtime()?.block_on(dev::run(root, &args.host(), port, cf_config)))
}

fn explain_arg(args: &Args) -> Result<Option<Option<String>>, String> {
    if !args.flag("explain") {
        no_positional(args)?;
        return Ok(None);
    }
    match args.positional.as_slice() {
        [] => Ok(Some(None)),
        [route] => Ok(Some(Some(route.clone()))),
        [_, extra, ..] => Err(format!("unexpected argument '{extra}'")),
    }
}

fn cmd_build(args: &[String]) -> Result<i32, String> {
    let args = parse(args, &[], &["allow-outdated-core", "explain", "json"])?;
    let explain = explain_arg(&args)?;
    let json = args.flag("json");
    let root = app_root()?;
    install_skill(&root);
    let gate: Vec<_> = match upgrade::build_gate(&root, args.flag("allow-outdated-core")) {
        Ok(warning) => warning.into_iter().collect(),
        Err((error, message)) => {
            if json {
                println!("{}", report::build_error_json(&root, &[error], None));
                return Ok(1);
            }
            print_diagnostics(&root, &[error]);
            return Err(message);
        }
    };
    if !json {
        print_diagnostics(&root, &gate);
    }
    let started = Instant::now();
    let opts = pragma_compiler::BuildOptions { root: root.clone(), out_dir: root.join(DIST), mode: pragma_compiler::Mode::Prod };
    match pragma_compiler::build(&opts) {
        Ok(mut report) if json => {
            report.warnings.splice(0..0, gate);
            let route = explain.as_ref().and_then(|r| r.as_deref());
            match report::build_json(&root, &report, started.elapsed().as_millis(), route) {
                Ok(out) => {
                    println!("{out}");
                    Ok(0)
                }
                Err(message) => {
                    println!("{}", report::build_error_json(&root, &report.warnings, Some(&message)));
                    Ok(1)
                }
            }
        }
        Err(mut diagnostics) if json => {
            diagnostics.splice(0..0, gate);
            println!("{}", report::build_error_json(&root, &diagnostics, None));
            Ok(1)
        }
        Ok(report) => {
            print_diagnostics(&root, &report.warnings);
            print_summary(&report);
            println!("{}", report::out().dim(&format!("dist/ built in {} ms", started.elapsed().as_millis())));
            if let Some(route) = explain {
                println!();
                print!("{}", report::explain(&report, route.as_deref())?);
            }
            Ok(0)
        }
        Err(diagnostics) => {
            print_diagnostics(&root, &diagnostics);
            Ok(1)
        }
    }
}

fn cmd_check(args: &[String]) -> Result<i32, String> {
    let parsed = parse_options(args, &[], &["strict", "json"])?;
    let strict = parsed.flag("strict");
    let root = app_root()?;
    install_skill(&root);
    let mut diagnostics: Vec<_> = upgrade::outdated(&root).into_iter().collect();
    diagnostics.extend(pragma_compiler::check(&root));
    let status = check_status(&mut diagnostics, strict);
    if parsed.flag("json") {
        println!("{}", report::check_json(&root, &diagnostics));
        return Ok(status);
    }
    print_diagnostics(&root, &diagnostics);
    if diagnostics.is_empty() {
        println!("no problems found");
    }
    Ok(status)
}

fn cmd_test(args: &[String]) -> Result<i32, String> {
    let args = parse(args, &[], &["json"])?;
    let json = args.flag("json");
    let root = app_root()?;
    install_skill(&root);
    if let Some(warning) = upgrade::outdated(&root) {
        return Err(warning.message);
    }
    let files = test::files(&root, &args.positional);
    if files.is_empty() {
        return Err(if args.positional.is_empty() { "no tests: write tests/<name>.test.js (.pragma/docs/testing.md)".into() } else { format!("no file in tests/ matches '{}'", args.positional.join(" ")) });
    }
    let opts = pragma_compiler::BuildOptions { root: root.clone(), out_dir: root.join(layout::TEST_OUT), mode: pragma_compiler::Mode::Dev };
    if let Err(diagnostics) = pragma_compiler::build(&opts) {
        if json {
            println!("{}", report::build_error_json(&root, &diagnostics, None));
        } else {
            print_diagnostics(&root, &diagnostics);
        }
        return Ok(1);
    }
    test::run(&root, &files, json)
}

fn cmd_upgrade(args: &[String]) -> Result<i32, String> {
    parse_options(args, &[], &[])?;
    let root = app_root()?;
    let version = env!("CARGO_PKG_VERSION");
    let prev = upgrade::installed_version(&root);
    let changes = upgrade::upgrade(&root)?;
    install_skill(&root);
    if skill::ignore(&root)? {
        println!("  updated  .gitignore (pragma skill links)");
    }
    if changes.is_empty() {
        println!(".pragma/ is already at pragma {version}");
        return Ok(0);
    }
    for (label, paths) in [("updated", &changes.updated), ("added", &changes.added), ("removed", &changes.removed)] {
        for path in paths {
            println!("  {label:<8} {path}");
        }
    }
    let untouched = if changes.removes_legacy_files() {
        "the old core/ files listed above were removed; your other files were not touched"
    } else {
        "other files outside .pragma/ were not touched"
    };
    let span = match prev {
        Some(from) if from != version => format!("from {from} to {version}"),
        _ => format!("to pragma {version}"),
    };
    println!(".pragma/ upgraded {span} ({} file(s) changed); {untouched}", changes.len());
    Ok(0)
}

fn cmd_self_update(args: &[String]) -> Result<i32, String> {
    let args = parse(args, &[], &[])?;
    let requested = match args.positional.as_slice() {
        [] => None,
        [v] => Some(v.as_str()),
        _ => return Err("usage: pragma self-update [version|dev]".into()),
    };
    self_update::run(requested)?;
    Ok(0)
}

fn install_skill(root: &Path) {
    for problem in skill::install(root) {
        eprintln!("{} {problem}", report::err().yellow("warning:"));
    }
}

fn check_status(diagnostics: &mut [pragma_diag::Diagnostic], strict: bool) -> i32 {
    if strict {
        for d in diagnostics.iter_mut() {
            d.severity = pragma_diag::Severity::Error;
        }
    }
    diagnostics.iter().any(|d| d.severity == pragma_diag::Severity::Error) as i32
}

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = std::fs::read_dir(dir) else { return };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() { walk_files(&path, out) } else { out.push(path) }
    }
}

pub async fn shutdown() {
    #[cfg(unix)]
    {
        let mut term = tokio::signal::unix::signal(tokio::signal::unix::SignalKind::terminate()).expect("SIGTERM");
        tokio::select! {
            _ = tokio::signal::ctrl_c() => {}
            _ = term.recv() => {}
        }
    }
    #[cfg(not(unix))]
    let _ = tokio::signal::ctrl_c().await;
}

fn cmd_serve(args: &[String]) -> Result<i32, String> {
    let args = parse_options(args, &["port", "host"], &[])?;
    let port = args.port(3000)?;
    let host = args.host();
    let root = current_dir()?;
    let client = root.join(DIST).join(CLIENT);
    if !client.is_dir() {
        return Err(format!("{DIST}/{CLIENT} does not exist; run `pragma build` first"));
    }
    runtime()?.block_on(async move {
        let started = Instant::now();
        let site = tokio::task::spawn_blocking(move || server::Site::new(client, server::Mode::Serve)).await.map_err(|e| e.to_string())?;
        println!("{}", report::out().dim(&format!("files compressed in {} ms", started.elapsed().as_millis())));
        let listener = tokio::net::TcpListener::bind((host.as_str(), port)).await.map_err(|e| format!("cannot listen on {host}:{port}: {e}"))?;
        let mut node = node::Node::new(root.join(DIST).join(NODE_ENTRY), root.clone(), false, &host);
        node.sync(&site).await;
        tokio::spawn(server::serve(listener, site));
        println!("pragma serve at http://{}:{port}", dev::display_host(&host));
        shutdown().await;
        node.stop().await;
        Ok(0)
    })
}

#[cfg(test)]
mod tests {
    use super::{check_status, explain_arg, parse};
    use pragma_diag::Diagnostic;

    #[test]
    fn flags_go_anywhere_and_options_take_values() {
        let args = |list: &[&str]| list.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        let parsed = parse(&args(&["--port", "--cf", "3000"]), &["port"], &["cf"]).unwrap();
        assert!(parsed.flag("cf"));
        assert_eq!(parsed.port(1), Ok(3000));
        assert_eq!(parse(&args(&["--strict=1"]), &[], &["strict"]).err().unwrap(), "unknown option '--strict'");
        assert_eq!(parse(&args(&["--strict"]), &["port"], &[]).err().unwrap(), "missing value for '--strict'");
        assert_eq!(parse(&args(&["--port=1", "x"]), &["port"], &[]).unwrap().positional, ["x"]);
    }

    #[test]
    fn explain_takes_an_optional_route() {
        let explain = |list: &[&str]| explain_arg(&parse(&list.iter().map(|s| s.to_string()).collect::<Vec<_>>(), &[], &["allow-outdated-core", "explain"]).unwrap());
        assert_eq!(explain(&[]), Ok(None));
        assert_eq!(explain(&["--explain"]), Ok(Some(None)));
        assert_eq!(explain(&["--explain", "/todos"]), Ok(Some(Some("/todos".into()))));
        assert_eq!(explain(&["/todos"]), Err("unexpected argument '/todos'".into()));
        assert_eq!(explain(&["--explain", "/a", "/b"]), Err("unexpected argument '/b'".into()));
    }

    #[test]
    fn strict_turns_warnings_into_errors() {
        let mut d = vec![Diagnostic::warning("a.html", 1, 1, "a11y/img-alt", "x")];
        assert_eq!(check_status(&mut d, false), 0);
        assert_eq!(check_status(&mut d, true), 1);
        assert_eq!(check_status(&mut [], true), 0);
    }
}
