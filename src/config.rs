// Settings of fili-file: ~/.config/filigrane/fili-file.toml (flat keys `key = value`, no dependency).
// The defaults live here (the theme keys are read by the kit, fili_ui::theme); the file is optional. State changed by hand (view, columns) stays in
// ~/.local/state/filigrane/ and takes precedence over the config.
use fili_ui::theme as kit;
pub use fili_ui::theme::json_str;
use std::env;
use std::path::PathBuf;

const APP: &str = "fili-file";

// independent user settings, one per config key
#[allow(clippy::struct_excessive_bools)]
#[derive(Debug, PartialEq)]
pub struct Config {
    pub view: Option<String>, // "list" | "grid" | "columns"
    pub show_hidden: bool,
    pub window_buttons: bool, // close and window-actions buttons at the right of the toolbar
    pub sort: i32,            // index into fs::Key
    pub sort_desc: bool,
    pub columns: Option<String>,     // "size,modified"
    pub start: Option<String>,       // folder opened when started without an argument
    pub icon_theme: Option<String>, // freedesktop icon theme; default: the desktop's (see icon_theme.rs)
    pub folder_icon: Option<String>, // icon name for every folder; default: the theme's X-Fili-FolderIcon, else "folder"
    pub file_icon: Option<String>, // icon name for every regular file; default: the theme's X-Fili-FileIcon, else by type
    pub resident: bool, // keep a spare window loaded in the background so that Casier opens at once (see spare.rs)
}

impl Default for Config {
    fn default() -> Self {
        Config {
            view: None,
            show_hidden: false,
            window_buttons: true,
            sort: 2,
            sort_desc: true,
            columns: None,
            start: None,
            icon_theme: None,
            folder_icon: None,
            file_icon: None,
            resident: false,
        }
    }
}

pub fn path() -> PathBuf {
    let home = env::var("HOME").unwrap_or_default();
    let dir = env::var("XDG_CONFIG_HOME").unwrap_or_else(|_| format!("{home}/.config"));
    PathBuf::from(dir).join("filigrane/fili-file.toml")
}

// Parts of the window that can be left out: the header (`header`, headless windows) and the footer (`footer`, status bar),
// `[window] header = false` / `footer = false` (written by `fili-theme header|footer off`) in fili-file.toml, which takes
// precedence, or in the shared ~/.config/filigrane/theme.toml; the command-line flags --no-header / --header and
// --no-footer / --footer win over both. Absent or invalid: the part is shown.
#[cfg(test)]
pub fn window_layers(key: &str, global: &str, user: &str, args: &[String]) -> bool {
    kit::window_layers(key, global, user, args)
}

pub fn window_part(key: &str, args: &[String]) -> bool {
    kit::window_part(APP, key, args)
}

// Incidents (src/logs.rs): a crash or a QML error is recorded and reported to the user, unless `[debug] incidents = "off"`
pub fn incidents_on() -> bool {
    kit::setting(APP, "debug", "incidents").as_deref() != Some("off")
}

pub fn load() -> Config {
    parse(&std::fs::read_to_string(path()).unwrap_or_default())
}

pub fn parse(text: &str) -> Config {
    let mut c = Config::default();
    let mut in_section = false;
    for line in text.lines() {
        let line = strip_comment(line).trim();
        if line.starts_with('[') && !line.contains('=') {
            in_section = true;
            continue;
        }
        if in_section {
            continue;
        }
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let v = v.trim().trim_matches('"').trim();
        match k.trim() {
            "view" if v == "list" || v == "grid" || v == "columns" => c.view = Some(v.into()),
            "show_hidden" => c.show_hidden = v == "true",
            "window_buttons" => c.window_buttons = v != "false",
            "sort" => {
                if let Some(i) = [
                    "name",
                    "size",
                    "date",
                    "kind",
                    "created",
                    "permissions",
                    "owner",
                ]
                .iter()
                .position(|n| *n == v)
                {
                    c.sort = i32::try_from(i).unwrap_or_default();
                }
            }
            "sort_desc" => c.sort_desc = v == "true",
            "columns" if !v.is_empty() => c.columns = Some(v.replace(' ', "")),
            "start" if !v.is_empty() => c.start = Some(v.into()),
            "icon_theme" if !v.is_empty() => c.icon_theme = Some(v.into()),
            "folder_icon" if !v.is_empty() => c.folder_icon = Some(v.into()),
            "file_icon" if !v.is_empty() => c.file_icon = Some(v.into()),
            "resident" => c.resident = v == "true",
            _ => {}
        }
    }
    c
}

// Cuts at the first "#" outside quotes (colors such as "#1c222b" contain one)
fn strip_comment(line: &str) -> &str {
    let mut quoted = false;
    for (i, ch) in line.char_indices() {
        match ch {
            '"' => quoted = !quoted,
            '#' if !quoted => return &line[..i],
            _ => {}
        }
    }
    line
}

// Tone [dark, dark bright, light, light bright] of an accent name, `default` if the name is unknown
pub fn accent_tone(name: &str) -> Vec<String> {
    let tones = kit::Layers::load(Some(APP)).accents();
    tones
        .get(name)
        .or_else(|| tones.get("default"))
        .cloned()
        .unwrap_or_default()
}

// Neutral colour of the theme in use for a mode (its secondary text), None when it has none
pub fn neutral(light: bool) -> Option<String> {
    kit::resolve(Some(APP), if light { "light" } else { "dark" }, "default")
        .get("text_secondary")
        .filter(|c| kit::valid_color(c))
        .cloned()
}

// Theme merged by the kit's reader: the application's file over theme.toml over the theme in use ([theme] base)
// over the reference, as JSON
pub fn theme_json() -> String {
    kit::theme_json(Some(APP))
}

#[cfg(test)]
mod tests {
    use super::*;

    // The documented example must list every setting and, left commented, change nothing
    #[test]
    fn window_layers_flag_then_app_then_global() {
        let header_layers = |g: &str, u: &str, a: &[String]| window_layers("header", g, u, a);
        let none: Vec<String> = vec![];
        let flag = |f: &str| vec!["/path".to_string(), f.to_string()];
        assert!(header_layers("", "", &none));
        assert!(!header_layers("[window]\nheader = false\n", "", &none));
        assert!(header_layers(
            "[window]\nheader = false\n",
            "[window]\nheader = true # on\n",
            &none
        ));
        assert!(!header_layers("", "[window]\nheader = \"false\"\n", &none));
        assert!(header_layers(
            "[window]\nheader = false\n",
            "",
            &flag("--header")
        ));
        assert!(!header_layers(
            "",
            "[window]\nheader = true\n",
            &flag("--no-header")
        ));
        assert!(header_layers("[window]\nheader = maybe\n", "", &none));
        // The footer is independent of the header
        assert!(!window_layers(
            "footer",
            "[window]\nfooter = false\n",
            "",
            &none
        ));
        assert!(window_layers(
            "header",
            "[window]\nfooter = false\n",
            "",
            &none
        ));
        assert!(!window_layers(
            "footer",
            "",
            "",
            &["--no-footer".to_string()]
        ));
        assert!(window_layers(
            "footer",
            "[window]\nfooter = false\n",
            "",
            &["--footer".to_string()]
        ));
    }

    #[test]
    fn example_file_documents_every_setting() {
        let example = include_str!("../fili-file.toml");
        assert_eq!(parse(example), Config::default());
        for key in [
            "view",
            "show_hidden",
            "sort",
            "sort_desc",
            "window_buttons",
            "columns",
            "start",
            "icon_theme",
            "folder_icon",
            "file_icon",
        ] {
            assert!(
                example.contains(&format!("\n# {key} = ")),
                "setting {key} is missing from fili-file.toml"
            );
        }
        for (key, _) in fili_ui::theme::KEYS {
            assert!(
                example.contains(&format!("\n# {key} = ")),
                "theme key {key} is missing from fili-file.toml"
            );
        }
    }

    #[test]
    fn parses_settings() {
        let c = parse(
            "# x\nview = \"grid\"\nshow_hidden = true # yes\nwindow_buttons = false\nsort = \"size\"\nsort_desc = false\ncolumns = \"size, kind\"\nstart = \"~/Documents\"\nicon_theme = \"Papirus\"\nfolder_icon = \"folder-blue\"\nfile_icon = \"text-x-generic\"\nresident = true\nbad\nview2 = 1\n",
        );
        assert_eq!(
            c,
            Config {
                view: Some("grid".into()),
                show_hidden: true,
                window_buttons: false,
                sort: 1,
                sort_desc: false,
                columns: Some("size,kind".into()),
                start: Some("~/Documents".into()),
                icon_theme: Some("Papirus".into()),
                folder_icon: Some("folder-blue".into()),
                file_icon: Some("text-x-generic".into()),
                resident: true,
            }
        );
        assert_eq!(parse("view = \"x\"\nsort = \"zz\""), Config::default());
    }

    #[test]
    fn theme_keys_do_not_leak_into_settings() {
        assert_eq!(
            parse("[theme]\nview = \"grid\"\n[theme.dark]\nstart = \"/x\"\n"),
            Config::default()
        );
        assert_eq!(
            parse("view = \"grid\"\n[theme]\nsize = 14\n").view,
            Some("grid".into())
        );
    }
}
