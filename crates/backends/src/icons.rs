//! Finds an app's icon file from its app ID, using `.desktop` files and
//! icon themes (the freedesktop.org standards most Linux desktops follow).

use std::collections::HashSet;
use std::env;
use std::fs;
use std::path::{Path, PathBuf};

/// Icon themes searched, in order. `hicolor` is the standard fallback theme
/// that apps install into; Yaru is Ubuntu's default.
const THEMES: [&str; 3] = ["hicolor", "Yaru", "Adwaita"];

/// Icon size folders searched, best first.
const SIZES: [&str; 7] = [
    "scalable", "512x512", "256x256", "128x128", "96x96", "64x64", "48x48",
];

/// Icon file types searched, best first.
const EXTENSIONS: [&str; 2] = ["svg", "png"];

/// The parts of a `.desktop` file Wheelie cares about.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DesktopEntry {
    /// Where the file is.
    pub path: PathBuf,
    /// File name without `.desktop`, e.g. `org.gnome.Terminal`.
    pub id: String,
    /// The `Name=` value: the friendly app name, e.g. `Firefox` or `Terminal`.
    pub name: Option<String>,
    /// The `Icon=` value: an icon name or an absolute path.
    pub icon: Option<String>,
    /// The `StartupWMClass=` value, if any.
    pub wm_class: Option<String>,
    /// The program name from `Exec=`, e.g. `code`.
    pub exec: Option<String>,
    /// `NoDisplay=true`: a helper entry that menus don't show.
    pub no_display: bool,
}

/// Looks up icons for app IDs. Scans `.desktop` files once, when created.
#[derive(Debug, Clone, Default)]
pub struct IconFinder {
    entries: Vec<DesktopEntry>,
    data_dirs: Vec<PathBuf>,
}

impl IconFinder {
    /// Creates a finder that searches the standard system and user folders.
    pub fn new() -> Self {
        Self::with_dirs(default_data_dirs())
    }

    /// Creates a finder that searches only these data folders (each one
    /// like `/usr/share`, containing `applications/` and `icons/`).
    pub fn with_dirs(data_dirs: Vec<PathBuf>) -> Self {
        let entries = data_dirs
            .iter()
            .flat_map(|dir| read_entries(&dir.join("applications")))
            .collect();
        Self { entries, data_dirs }
    }

    /// The `.desktop` entry that best matches `app_id`, if any.
    pub fn entry_for(&self, app_id: &str) -> Option<&DesktopEntry> {
        self.entries
            .iter()
            .filter_map(|entry| match_score(entry, app_id).map(|score| (score, entry)))
            // Best score wins; on a tie, prefer entries shown in menus.
            .max_by_key(|(score, entry)| (*score, !entry.no_display))
            .map(|(_, entry)| entry)
    }

    /// Friendly display name for `app_id` from its `.desktop` file's `Name=`
    /// field, if one can be found.
    pub fn name(&self, app_id: &str) -> Option<&str> {
        self.entry_for(app_id)?.name.as_deref()
    }

    /// Path to the icon file for `app_id`, if one can be found.
    pub fn find(&self, app_id: &str) -> Option<PathBuf> {
        let icon = self.entry_for(app_id)?.icon.as_deref()?;
        self.resolve_icon(icon)
    }

    /// Turns an `Icon=` value into a file path.
    fn resolve_icon(&self, icon: &str) -> Option<PathBuf> {
        let path = Path::new(icon);
        if path.is_absolute() {
            return path.is_file().then(|| path.to_path_buf());
        }

        for dir in &self.data_dirs {
            for theme in THEMES {
                for size in SIZES {
                    for ext in EXTENSIONS {
                        let candidate = dir
                            .join("icons")
                            .join(theme)
                            .join(size)
                            .join("apps")
                            .join(format!("{icon}.{ext}"));
                        if candidate.is_file() {
                            return Some(candidate);
                        }
                    }
                }
            }
        }

        // Last resort: the old shared pixmaps folder.
        EXTENSIONS
            .iter()
            .map(|ext| PathBuf::from(format!("/usr/share/pixmaps/{icon}.{ext}")))
            .find(|p| p.is_file())
    }
}

/// The folders that hold `applications/` and `icons/`, most specific first.
fn default_data_dirs() -> Vec<PathBuf> {
    let home = env::var_os("HOME").map(PathBuf::from);

    let mut dirs = Vec::new();
    match env::var_os("XDG_DATA_HOME") {
        Some(dir) => dirs.push(PathBuf::from(dir)),
        None => dirs.extend(home.as_ref().map(|h| h.join(".local/share"))),
    }

    let system = env::var("XDG_DATA_DIRS").unwrap_or_else(|_| "/usr/local/share:/usr/share".into());
    dirs.extend(
        system
            .split(':')
            .filter(|s| !s.is_empty())
            .map(PathBuf::from),
    );

    // Snap and Flatpak apps, in case XDG_DATA_DIRS doesn't list them.
    dirs.push(PathBuf::from("/var/lib/snapd/desktop"));
    dirs.push(PathBuf::from("/var/lib/flatpak/exports/share"));
    dirs.extend(home.map(|h| h.join(".local/share/flatpak/exports/share")));

    let mut seen = HashSet::new();
    dirs.retain(|d| seen.insert(d.clone()));
    dirs
}

/// Reads every `.desktop` file in one folder. Unreadable files are skipped.
fn read_entries(dir: &Path) -> Vec<DesktopEntry> {
    let Ok(files) = fs::read_dir(dir) else {
        return Vec::new();
    };
    files
        .flatten()
        .map(|file| file.path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "desktop"))
        .filter_map(|path| {
            let contents = fs::read_to_string(&path).ok()?;
            parse_desktop_entry(&path, &contents)
        })
        .collect()
}

/// Parses the `[Desktop Entry]` section of a `.desktop` file. Returns
/// `None` for hidden (deleted) entries.
fn parse_desktop_entry(path: &Path, contents: &str) -> Option<DesktopEntry> {
    let id = path.file_stem()?.to_string_lossy().into_owned();
    let mut entry = DesktopEntry {
        path: path.to_path_buf(),
        id,
        name: None,
        icon: None,
        wm_class: None,
        exec: None,
        no_display: false,
    };

    let mut in_main_section = false;
    for line in contents.lines() {
        let line = line.trim();
        if line.starts_with('[') {
            in_main_section = line == "[Desktop Entry]";
            continue;
        }
        if !in_main_section {
            continue;
        }
        let Some((key, value)) = line.split_once('=') else {
            continue;
        };
        let value = value.trim();
        match key.trim() {
            "Name" => entry.name = (!value.is_empty()).then(|| value.to_string()),
            "Icon" => entry.icon = Some(value.to_string()),
            "StartupWMClass" => entry.wm_class = Some(value.to_string()),
            "Exec" => entry.exec = program_name(value),
            "NoDisplay" => entry.no_display = value == "true",
            "Hidden" if value == "true" => return None,
            _ => {}
        }
    }
    Some(entry)
}

/// The program's file name from an `Exec=` line, skipping `env` and
/// `VAR=value` prefixes: `env A=1 /usr/bin/code %F` gives `code`.
fn program_name(exec: &str) -> Option<String> {
    let program = exec
        .split_whitespace()
        .find(|word| *word != "env" && !word.contains('='))?;
    let program = program.trim_matches('"');
    Path::new(program)
        .file_name()
        .map(|name| name.to_string_lossy().into_owned())
}

/// How well a desktop entry matches an app ID (higher is better), or
/// `None` if it doesn't match. Comparisons ignore upper/lower case.
fn match_score(entry: &DesktopEntry, app_id: &str) -> Option<u8> {
    let app = app_id.to_lowercase();
    if app.is_empty() {
        return None;
    }
    let same = |value: &Option<String>| value.as_ref().is_some_and(|v| v.to_lowercase() == app);

    if same(&entry.wm_class) {
        return Some(4);
    }
    if entry.id.to_lowercase() == app {
        return Some(3);
    }
    if same(&entry.icon) {
        return Some(2);
    }

    // Loose match on the last part of the names, e.g. `Gnome-terminal` and
    // `org.gnome.Terminal` both end in "terminal".
    let app_tail = last_part(&app);
    let candidates = [Some(&entry.id), entry.exec.as_ref(), entry.icon.as_ref()];
    let loose = candidates
        .into_iter()
        .flatten()
        .any(|name| last_part(&name.to_lowercase()) == app_tail);
    loose.then_some(1)
}

/// The text after the last `.`, `-` or `_`: `com.microsoft.vscode` gives
/// `vscode`.
fn last_part(name: &str) -> &str {
    name.rsplit(['.', '-', '_']).next().unwrap_or(name)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(id: &str, contents: &str) -> DesktopEntry {
        let path = PathBuf::from(format!("/apps/{id}.desktop"));
        parse_desktop_entry(&path, contents).expect("entry should parse")
    }

    const TERMINAL: &str = "\
[Desktop Entry]
Name=Terminal
Name[de]=Terminal
Exec=gnome-terminal --window
Icon=org.gnome.Terminal

[Desktop Action new-window]
Name=New Window
Icon=ignored-icon
";

    #[test]
    fn parses_main_section_only() {
        let e = entry("org.gnome.Terminal", TERMINAL);
        assert_eq!(e.id, "org.gnome.Terminal");
        assert_eq!(e.name.as_deref(), Some("Terminal"));
        assert_eq!(e.icon.as_deref(), Some("org.gnome.Terminal"));
        assert_eq!(e.exec.as_deref(), Some("gnome-terminal"));
        assert_eq!(e.wm_class, None);
    }

    #[test]
    fn finds_friendly_name() {
        let finder = IconFinder {
            entries: vec![
                entry("org.gnome.Terminal", TERMINAL),
                entry("nameless", "[Desktop Entry]\nIcon=nameless\n"),
                entry("blank", "[Desktop Entry]\nName=\nIcon=blank\n"),
            ],
            data_dirs: Vec::new(),
        };
        assert_eq!(finder.name("Gnome-terminal"), Some("Terminal"));
        assert_eq!(finder.name("nameless"), None);
        assert_eq!(finder.name("blank"), None);
        assert_eq!(finder.name("unknown-app"), None);
    }

    #[test]
    fn hidden_entries_are_skipped() {
        let path = PathBuf::from("/apps/old.desktop");
        assert_eq!(
            parse_desktop_entry(&path, "[Desktop Entry]\nHidden=true\n"),
            None
        );
    }

    #[test]
    fn program_name_skips_env_and_paths() {
        assert_eq!(
            program_name("/usr/share/code/code %F").as_deref(),
            Some("code")
        );
        assert_eq!(
            program_name("env BAMF_DESKTOP_FILE_HINT=x /snap/bin/firefox %u").as_deref(),
            Some("firefox")
        );
        assert_eq!(program_name(""), None);
    }

    #[test]
    fn wm_class_beats_other_matches() {
        let by_class = entry(
            "code",
            "[Desktop Entry]\nStartupWMClass=Code\nIcon=vscode\n",
        );
        assert_eq!(match_score(&by_class, "code"), Some(4));
        assert_eq!(match_score(&by_class, "CODE"), Some(4));
    }

    #[test]
    fn real_app_ids_match() {
        let firefox = entry(
            "firefox_firefox",
            "[Desktop Entry]\nIcon=/snap/firefox.png\n",
        );
        let terminal = entry("org.gnome.Terminal", TERMINAL);
        let eog = entry("org.gnome.eog", "[Desktop Entry]\nIcon=org.gnome.eog\n");

        assert_eq!(match_score(&firefox, "firefox_firefox"), Some(3));
        assert_eq!(match_score(&terminal, "Gnome-terminal"), Some(1));
        assert_eq!(match_score(&eog, "Eog"), Some(1));
        assert_eq!(match_score(&eog, "firefox_firefox"), None);
    }

    #[test]
    fn prefers_entries_shown_in_menus() {
        let finder = IconFinder {
            entries: vec![
                entry("code", "[Desktop Entry]\nIcon=vscode\n"),
                entry(
                    "code-url-handler",
                    "[Desktop Entry]\nIcon=vscode\nNoDisplay=true\n",
                ),
            ],
            data_dirs: Vec::new(),
        };
        let found = finder
            .entry_for("com.microsoft.VSCode")
            .map(|e| e.id.as_str());
        assert_eq!(found, Some("code"));
    }

    #[test]
    fn last_part_splits_on_separators() {
        assert_eq!(last_part("com.microsoft.vscode"), "vscode");
        assert_eq!(last_part("gnome-terminal"), "terminal");
        assert_eq!(last_part("firefox"), "firefox");
    }

    #[test]
    fn finds_icon_file_in_a_theme() -> std::io::Result<()> {
        // Build a fake data folder in the system temp directory.
        let root = env::temp_dir().join(format!("wheelie-icons-{}", std::process::id()));
        let apps = root.join("applications");
        let icons = root.join("icons/hicolor/scalable/apps");
        fs::create_dir_all(&apps)?;
        fs::create_dir_all(&icons)?;
        fs::write(
            apps.join("org.gnome.eog.desktop"),
            "[Desktop Entry]\nIcon=org.gnome.eog\n",
        )?;
        fs::write(icons.join("org.gnome.eog.svg"), "<svg/>")?;

        let finder = IconFinder::with_dirs(vec![root.clone()]);
        let found = finder.find("Eog");
        let missing = finder.find("not-an-app");
        fs::remove_dir_all(&root)?;

        assert_eq!(found, Some(icons.join("org.gnome.eog.svg")));
        assert_eq!(missing, None);
        Ok(())
    }
}
