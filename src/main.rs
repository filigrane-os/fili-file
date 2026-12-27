// fili-file: file manager of Filigrane. Engine in Rust (folder reading, sorting, icons, opening),
// interface in QML with the tokens of the fili-shell (qml/FiliTheme.qml). Usage: fili-file [folder | file | file://...]
// Links the Fili.UI QML module (shared controls) and its initializer into the binary
use fili_ui as _;

mod about;
mod appearance;
mod apps;
mod archive;
// The cxx-qt bridge: its generated glue is unsafe by nature (cxx-qt-build accepts no attribute on the bridge itself, hence
// on the module); the hand-written code only calls the model's begin/end notifications, each with a SAFETY comment.
// The generated constructor returns a Box.
#[allow(unsafe_code, clippy::unnecessary_box_returns)]
mod bridge;
mod config;
mod context;
mod creds;
mod discover;
mod fs;
#[allow(dead_code)]
mod i18n;
mod icon_theme;
mod icons;
mod logs;
mod ops;
mod pick;
mod portal;
mod print;
mod process_name;
mod query;
mod scrub;
mod spare;
mod state;
mod tools;
mod usage;
mod visits;
mod volumes;
mod watch;
mod window;
// The FFI calls without a safe wrapper (libc, a Qt symbol): the only unsafe code outside the cxx-qt bridge
#[allow(unsafe_code)]
mod sys;

use cxx_qt_lib::{QGuiApplication, QQmlApplicationEngine, QString, QUrl};

fn main() {
    // Command to an open instance (assistant): fili-file ctl goto|show ...
    let args: Vec<String> = std::env::args().collect();
    // Archiveur (see archive.rs): `fili-archive` and `archiveur` are other names of this binary, and `fili-file archive ...`
    // does the same. It runs before Qt starts.
    let name = args
        .first()
        .and_then(|a| std::path::Path::new(a).file_name())
        .map(|n| n.to_string_lossy().into_owned());
    if matches!(name.as_deref(), Some("fili-archive" | "archiveur")) {
        std::process::exit(archive::run_cli(&args[1..]));
    }
    // Informational flags, before Qt starts (without them the flag would open a window)
    match args.get(1).map(String::as_str) {
        Some("-V" | "--version") => {
            println!("fili-file {}", env!("CARGO_PKG_VERSION"));
            return;
        }
        Some("-h" | "--help") => {
            println!(
                "fili-file {}: Casier, the file manager of Filigrane\n\nUsage: fili-file [PATH...]       open a window\n       fili-file ctl ...         command an open window\n       fili-file archive ...     Archiveur (also fili-archive, archiveur)\n       fili-file --portal        FileChooser portal service\n       fili-file -V, --version   print the version",
                env!("CARGO_PKG_VERSION")
            );
            return;
        }
        _ => {}
    }
    if args.get(1).is_some_and(|a| a == "archive") {
        std::process::exit(archive::run_cli(&args[2..]));
    }
    if args.get(1).is_some_and(|a| a == "ctl") {
        match context::ctl(&args[2..]) {
            Ok(answer) => println!("{answer}"),
            Err(e) => {
                eprintln!("fili-file ctl: {e}");
                std::process::exit(1);
            }
        }
        return;
    }
    // FileChooser portal service: no interface, started by D-Bus (see portal.rs)
    if std::env::args().any(|a| a == "--portal") {
        // A service for other applications, not a window of Casier: its own name in ps, top and pkill
        process_name::set("fili-file-portal");
        if let Err(e) = portal::serve() {
            eprintln!("fili-file --portal: {e}");
            std::process::exit(1);
        }
        return;
    }
    // Resident mode (spare.rs): `fili-file spare ...` controls the spare; a launch that a loaded spare can take over is
    // handed to it (it shows its window at once); the spare itself takes its socket before loading the interface.
    if args.get(1).is_some_and(|a| a == "spare") {
        std::process::exit(spare::control(args.get(2).map_or("", String::as_str)));
    }
    if spare::is_spare() {
        spare::wait_delay();
        match spare::bind() {
            Some(listener) => bridge::set_spare_listener(listener),
            None => return,
        }
    } else if spare::claimable(&args[1..]) && spare::enabled() {
        if spare::claim(&args[1..]) {
            return;
        }
        // No spare yet (first launch of the session, it was lost, or an update replaced the binary): a detached process
        // loads one a little later, not during this start; it does not depend on this window staying open
        spare::start_later(3);
    }
    // The log of the window (Debug panel, View > Debug Logs): ~/.local/state/filigrane/logs/fili-file.log, panics and QML
    // errors become incidents (fili-incident)
    logs::init(
        "fili-file",
        "filigrane-os/fili-file",
        option_env!("FILI_FILE_GIT").unwrap_or(env!("CARGO_PKG_VERSION")),
        config::incidents_on(),
    );
    logs::capture_qt();
    let mut app = QGuiApplication::new();
    // Wayland app-id (niri rules, fili-file.desktop)
    QGuiApplication::set_desktop_file_name(&QString::from(if pick::get().is_some() {
        "fili-file-picker"
    } else {
        "fili-file"
    }));
    let mut engine = QQmlApplicationEngine::new();
    if let Some(mut engine) = engine.as_mut() {
        // Development (`make run`): the QML is read from the source folders instead of the binary, so a change of a .qml file
        // needs no build. FILI_QML_DIR holds Main.qml; FILI_UI_QML the kit's folder, searched before the compiled-in Fili.UI.
        if let Ok(dir) = std::env::var("FILI_UI_QML") {
            engine.as_mut().add_import_path(&QString::from(&dir));
        }
        match std::env::var("FILI_QML_DIR") {
            Ok(dir) => engine.load(&QUrl::from(&format!("file://{dir}/Main.qml"))),
            Err(_) => engine.load(&QUrl::from("qrc:/qt/qml/Fili/Files/qml/Main.qml")),
        }
    }
    if let Some(app) = app.as_mut() {
        std::process::exit(app.exec());
    }
}

#[cfg(test)]
mod tests {
    use std::{collections::HashMap, fs};

    fn read(rel: &str) -> String {
        fs::read_to_string(format!("{}/{rel}", env!("CARGO_MANIFEST_DIR"))).unwrap()
    }

    // A misspelled token does not fail at run time: the item just stays transparent
    #[test]
    fn every_theme_token_used_in_qml_is_defined() {
        let defined: Vec<String> = fs::read_to_string(env!("FILI_UI_THEME_QML"))
            .unwrap()
            .lines()
            .filter_map(|l| l.trim().strip_prefix("readonly property "))
            .filter_map(|l| Some(l.split(':').next()?.split_whitespace().last()?.to_string()))
            .chain(["alpha".to_string()])
            .collect();
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = entry.unwrap().path();
            if path.file_name().is_some_and(|n| n == "FiliTheme.qml") {
                continue;
            }
            let text = fs::read_to_string(&path).unwrap();
            for (i, _) in text.match_indices("FiliTheme.") {
                let name: String = text[i + 10..]
                    .chars()
                    .take_while(|c| c.is_alphanumeric() || *c == '_')
                    .collect();
                assert!(
                    defined.contains(&name),
                    "{}: FiliTheme.{name} is not defined",
                    path.display()
                );
            }
        }
    }

    // A function the QML calls on Fili or folder but that is not exposed (#[qinvokable]) is a run-time TypeError that no
    // other test sees: the button just does nothing
    #[test]
    // paired names read better than renamed ones
    #[allow(clippy::similar_names)]
    fn every_function_called_by_the_qml_is_exposed() {
        let bridge = read("src/bridge.rs");
        let lines: Vec<&str> = bridge.lines().map(str::trim).collect();
        // name used from QML -> exposed or not, for every `fn` declared in the bridge's extern block
        let mut exposed: HashMap<String, bool> = HashMap::new();
        for (i, l) in lines.iter().enumerate() {
            // Declarations of the extern block end with ";" (the functions of the impl blocks end with "{")
            let Some(rest) = l.strip_prefix("fn ").filter(|_| l.ends_with(';')) else {
                continue;
            };
            let rust = rest.split('(').next().unwrap_or("");
            let mut attrs = Vec::new();
            let mut j = i;
            while j > 0 && lines[j - 1].starts_with("#[") {
                j -= 1;
                attrs.push(lines[j]);
            }
            let cxx = attrs.iter().find_map(|a| {
                a.strip_prefix("#[cxx_name = \"")
                    .and_then(|r| r.strip_suffix("\"]"))
            });
            let camel = {
                let mut out = String::new();
                let mut up = false;
                for c in rust.chars() {
                    if c == '_' {
                        up = true;
                    } else if up {
                        out.extend(c.to_uppercase());
                        up = false;
                    } else {
                        out.push(c);
                    }
                }
                out
            };
            let ok = attrs
                .iter()
                .any(|a| *a == "#[qinvokable]" || a.starts_with("#[qsignal"));
            exposed.insert(cxx.map_or(camel, String::from), ok);
        }
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = entry.unwrap().path();
            let text = fs::read_to_string(&path).unwrap();
            for obj in ["Fili.", "folder."] {
                for (i, _) in text.match_indices(obj) {
                    let name: String = text[i + obj.len()..]
                        .chars()
                        .take_while(|c| c.is_alphanumeric() || *c == '_')
                        .collect();
                    if text[i + obj.len() + name.len()..].starts_with('(')
                        && let Some(false) = exposed.get(&name)
                    {
                        panic!(
                            "{}: {obj}{name}() is called but not exposed to QML (missing #[qinvokable])",
                            path.display()
                        );
                    }
                }
            }
        }
    }

    // A singleton that is not registered in build.rs is "not defined" at run time, which no other test would notice
    #[test]
    fn every_qml_singleton_is_registered() {
        let build = read("build.rs");
        for entry in fs::read_dir(format!("{}/qml", env!("CARGO_MANIFEST_DIR"))).unwrap() {
            let path = entry.unwrap().path();
            if fs::read_to_string(&path)
                .unwrap()
                .contains("pragma Singleton")
            {
                let name = path.file_name().unwrap().to_string_lossy().into_owned();
                assert!(
                    build.contains(&format!("\"qml/{name}\").singleton(true)")),
                    "{name} is not registered as a singleton in build.rs"
                );
            }
        }
    }
}
