pub mod environment;

use std::{
    collections::{BTreeMap, BTreeSet},
    env, fs,
    io::ErrorKind,
    os::unix::fs::PermissionsExt,
    path::{Path, PathBuf},
    process::Command,
};

use anyhow::{Context, Result, ensure};
use gio::{
    AppInfo, DesktopAppInfo,
    glib::{self, KeyFile, KeyFileFlags},
    prelude::*,
};

use crate::transaction::Transaction;

#[derive(Clone)]
pub enum Target {
    Types(Vec<String>),
    Terminal,
}

pub struct Application {
    pub id: String,
    pub name: String,
    pub icon: Option<String>,
    pub command: Option<String>,
    pub terminal: bool,
    types: Vec<String>,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug)]
pub enum Support {
    Full,
    Partial,
    Unknown,
}

impl Application {
    pub fn support(&self, target: &Target) -> Support {
        match target {
            Target::Terminal if self.terminal => Support::Full,
            Target::Types(types) if types.iter().all(|mime| self.types.contains(mime)) => {
                Support::Full
            }
            Target::Types(types) if types.iter().any(|mime| self.types.contains(mime)) => {
                Support::Partial
            }
            _ => Support::Unknown,
        }
    }
}

pub struct Catalog {
    pub apps: Vec<Application>,
    pub types: Vec<String>,
    pub handlers: BTreeMap<String, Option<String>>,
    pub terminal: Option<String>,
    pub terminal_helper: bool,
}

impl Catalog {
    pub fn load<'a>(common: impl Iterator<Item = &'a str>) -> Self {
        // Discover the complete searchable index, but resolve only the common
        // defaults here. The list requests the other handlers as rows appear.
        let handlers: BTreeMap<_, _> = common
            .map(|mime| (mime.to_owned(), handler_id(mime)))
            .collect();
        let mut types: BTreeSet<_> = gio::content_types_get_registered()
            .into_iter()
            .map(String::from)
            .chain(handlers.keys().cloned())
            .collect();
        // User-defined protocols may have no entry in the shared MIME database.
        for path in config_files("mimeapps.list") {
            let file = KeyFile::new();
            if file.load_from_file(path, KeyFileFlags::NONE).is_ok()
                && let Ok(keys) = file.keys("Default Applications")
            {
                types.extend(keys.iter().map(|key| key.to_string()));
            }
        }
        let mut apps = Vec::new();
        // Keep NoDisplay handlers (including user-created browser profiles).
        // GIO resolves desktop IDs, localized names, Hidden masks and XDG precedence.
        for info in AppInfo::all() {
            let Some(desktop) = info.downcast_ref::<DesktopAppInfo>() else {
                continue;
            };
            let Some(id) = info.id() else { continue };
            let supported: Vec<_> = info
                .supported_types()
                .into_iter()
                .map(String::from)
                .collect();
            types.extend(supported.iter().cloned());
            apps.push(Application {
                id: id.into(),
                name: info.name().into(),
                icon: desktop.string("Icon").map(String::from),
                command: desktop
                    .string("Exec")
                    .and_then(|exec| environment::launcher_command(&exec)),
                terminal: is_terminal(desktop),
                types: supported,
            });
        }
        apps.sort_by_cached_key(|app| (app.name.to_lowercase(), app.id.clone()));
        let types = types.into_iter().filter(|mime| valid_type(mime)).collect();
        let terminal_helper = glib::find_program_in_path("xdg-terminal-exec").is_some();
        let terminal = if terminal_helper {
            terminal_id()
        } else {
            terminal_files().into_iter().find_map(|file| {
                fs::read_to_string(file).ok()?.lines().find_map(|line| {
                    let id = line.trim().split(':').next()?;
                    apps.iter()
                        .find(|app| app.terminal && app.id == id)
                        .map(|app| app.id.clone())
                })
            })
        };
        Self {
            apps,
            types,
            handlers,
            terminal,
            terminal_helper,
        }
    }

    pub fn app(&self, id: &str) -> Option<&Application> {
        self.apps.iter().find(|app| app.id == id)
    }

    pub fn handler(&self, mime: &str) -> Option<&str> {
        self.handlers.get(mime)?.as_deref()
    }

    pub fn mixed(&self, target: &Target) -> bool {
        let Target::Types(types) = target else {
            return false;
        };
        types
            .windows(2)
            .any(|pair| self.handler(&pair[0]) != self.handler(&pair[1]))
    }

    pub fn current(&self, target: &Target) -> Option<&str> {
        match target {
            Target::Terminal => self.terminal.as_deref(),
            Target::Types(_) if self.mixed(target) => None,
            Target::Types(types) => self.handler(types.first()?),
        }
    }
}

pub fn handler_id(mime: &str) -> Option<String> {
    AppInfo::default_for_type(mime, false)
        .and_then(|app| app.id())
        .map(String::from)
}

fn valid_type(mime: &str) -> bool {
    mime.split_once('/').is_some_and(|(group, subtype)| {
        !group.is_empty()
            && !subtype.is_empty()
            && !subtype.contains('/')
            && mime
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"/.+_!#$&^~-".contains(&b))
    })
}

fn is_terminal(app: &DesktopAppInfo) -> bool {
    app.categories()
        .is_some_and(|s| s.split(';').any(|s| s == "TerminalEmulator"))
}

fn terminal_id() -> Option<String> {
    let output = Command::new("xdg-terminal-exec")
        .arg("--print-id")
        .output()
        .ok()?;
    if !output.status.success() {
        return None;
    }
    let id = std::str::from_utf8(&output.stdout)
        .ok()?
        .trim()
        .split(':')
        .next()?;
    id.ends_with(".desktop").then(|| id.to_owned())
}

fn config_files(name: &str) -> Vec<PathBuf> {
    let config = glib::user_config_dir();
    let mut paths: Vec<_> = env::var("XDG_CURRENT_DESKTOP")
        .unwrap_or_default()
        .split(':')
        .filter(|de| !de.is_empty() && !de.contains('/'))
        .map(|de| config.join(format!("{}-{name}", de.to_ascii_lowercase())))
        .collect();
    paths.push(config.join(name));
    paths
}

fn terminal_files() -> Vec<PathBuf> {
    config_files("xdg-terminals.list")
}

pub fn set_default(target: &Target, id: &str) -> Result<()> {
    ensure!(
        id.ends_with(".desktop") && !id.contains([';', '\n', '\r', '/', '\\']),
        "Invalid desktop ID"
    );
    let app = DesktopAppInfo::new(id)
        .context("Application unavailable. Refresh the list and try again.")?;
    let mut tx = Transaction::default();
    match target {
        Target::Terminal => {
            ensure!(is_terminal(&app), "Choose a terminal emulator");
            let files = terminal_files();
            let path = files
                .iter()
                .find(|path| path.exists())
                .unwrap_or_else(|| files.last().unwrap());
            let old = read_config(path)?;
            let mut list = format!("{id}\n");
            for line in old.split_inclusive('\n').filter(|line| line.trim() != id) {
                list.push_str(line);
            }
            write_config(&mut tx, path, &list)?;
            if glib::find_program_in_path("xdg-terminal-exec").is_some() {
                ensure!(
                    terminal_id().as_deref() == Some(id),
                    "xdg-terminal-exec did not select {id}. Restored the previous preference."
                );
            }
        }
        Target::Types(types) => {
            ensure!(
                !types.is_empty() && types.iter().all(|mime| valid_type(mime)),
                "Invalid file type"
            );
            let mut files = config_files("mimeapps.list");
            let generic = files.pop().unwrap();
            update_mime(&mut tx, &generic, types, id, true)?;
            // Only touch existing keys that would override the new user default.
            for path in files {
                update_mime(&mut tx, &path, types, id, false)?;
            }
            // GIO invalidates its cache asynchronously after a file replacement.
            // Keep the transaction open until the whole group resolves correctly.
            let deadline = std::time::Instant::now() + std::time::Duration::from_secs(1);
            while let Some(mime) = types
                .iter()
                .find(|mime| handler_id(mime).as_deref() != Some(id))
            {
                ensure!(
                    std::time::Instant::now() < deadline,
                    "The desktop did not select {id} for {mime}. Restored the previous defaults."
                );
                std::thread::sleep(std::time::Duration::from_millis(20));
            }
        }
    }
    tx.commit();
    Ok(())
}

fn read_config(path: &Path) -> Result<String> {
    match fs::read_to_string(path) {
        Err(err) if err.kind() == ErrorKind::NotFound => Ok(String::new()),
        result => result.with_context(|| format!("Could not read {}", path.display())),
    }
}

fn write_config(tx: &mut Transaction, path: &Path, text: &str) -> Result<()> {
    let mode = path
        .metadata()
        .map_or(0o600, |meta| meta.permissions().mode() & 0o777);
    tx.write(path, text.as_bytes(), mode, true)
        .with_context(|| format!("Could not update {}", path.display()))
}

fn update_mime(
    tx: &mut Transaction,
    path: &Path,
    types: &[String],
    id: &str,
    generic: bool,
) -> Result<()> {
    const DEFAULTS: &str = "Default Applications";
    const ADDED: &str = "Added Associations";
    const REMOVED: &str = "Removed Associations";
    let old = read_config(path)?;
    if old.is_empty() && !generic {
        return Ok(());
    }
    let file = KeyFile::new();
    file.load_from_data(
        &old,
        KeyFileFlags::KEEP_COMMENTS | KeyFileFlags::KEEP_TRANSLATIONS,
    )
    .with_context(|| format!("Could not parse {}", path.display()))?;
    let mut changed = false;
    for mime in types {
        if !generic && !file.has_key(DEFAULTS, mime).unwrap_or(false) {
            continue;
        }
        file.set_string(DEFAULTS, mime, id);
        changed = true;
        if generic {
            // Even apps that don't advertise this type need an association to be eligible.
            for group in [ADDED, REMOVED] {
                let previous = file.value(group, mime).unwrap_or_default();
                let mut entries: Vec<_> = previous
                    .split(';')
                    .filter(|entry| !entry.is_empty() && *entry != id)
                    .collect();
                if group == ADDED {
                    entries.insert(0, id);
                } else if !previous.split(';').any(|entry| entry == id) {
                    continue;
                }
                if entries.is_empty() {
                    file.remove_key(group, mime)?;
                } else {
                    file.set_value(group, mime, &format!("{};", entries.join(";")));
                }
            }
        }
    }
    if changed {
        write_config(tx, path, &file.to_data())?;
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn desktop_defaults() -> Result<()> {
        // GIO caches the XDG environment process-wide. Use a fresh process and
        // isolated user and system trees, never the developer's desktop.
        if env::var_os("TWCK_DEFAULTS_FIXTURE").is_none() {
            let root = tempfile::tempdir()?;
            let status = Command::new(env::current_exe()?)
                .args([
                    "--exact",
                    "defaults::tests::desktop_defaults",
                    "--nocapture",
                ])
                .env("TWCK_DEFAULTS_FIXTURE", root.path())
                .env("XDG_CONFIG_HOME", root.path().join("config"))
                .env("XDG_CONFIG_DIRS", root.path().join("etc"))
                .env("XDG_CACHE_HOME", root.path().join("cache"))
                .env("XDG_DATA_HOME", root.path().join("user"))
                .env("XDG_DATA_DIRS", root.path().join("system"))
                .env("XDG_CURRENT_DESKTOP", "Test:Other")
                .env("PATH", "/nonexistent")
                .status()?;
            assert!(status.success());
            return Ok(());
        }
        let root = PathBuf::from(env::var_os("TWCK_DEFAULTS_FIXTURE").unwrap());
        let config = root.join("config");
        assert_eq!(glib::user_config_dir(), config);
        fs::create_dir_all(&config)?;
        for (dir, id, fields) in [
            (
                "system",
                "system",
                "MimeType=text/html;x-scheme-handler/custom;",
            ),
            ("system", "hidden", ""),
            ("user", "hidden", "Hidden=true"),
            ("user", "profile", "NoDisplay=true"),
            ("user", "term", "Categories=System;TerminalEmulator;"),
        ] {
            let path = root.join(dir).join("applications");
            fs::create_dir_all(&path)?;
            fs::write(
                path.join(format!("{id}.desktop")),
                format!(
                    "[Desktop Entry]\nType=Application\nName={id}\nExec=/bin/true %U\n{fields}\n"
                ),
            )?;
        }
        let user = config.join("mimeapps.list");
        let desktop = config.join("test-mimeapps.list");
        fs::write(
            &desktop,
            "[Default Applications]\ntext/html=system.desktop\n",
        )?;
        fs::write(
            &user,
            "# keep this\n[Default Applications]\ntext/plain=system.desktop\nx-scheme-handler/local=system.desktop\n[Added Associations]\ntext/html=system.desktop;\n[Removed Associations]\ntext/html=profile.desktop;other.desktop;\n",
        )?;
        let target = Target::Types(vec!["text/html".into(), "x-scheme-handler/https".into()]);
        let load = || Catalog::load(["text/html", "x-scheme-handler/https"].into_iter());
        let before = load();
        assert_eq!(before.apps.len(), 3);
        assert_eq!(
            before.app("system.desktop").unwrap().support(&target),
            Support::Partial
        );
        assert!(
            before
                .types
                .iter()
                .any(|mime| mime == "x-scheme-handler/local")
        );
        assert!(
            before
                .types
                .iter()
                .any(|mime| mime == "x-scheme-handler/custom")
        );
        assert!(!before.handlers.contains_key("x-scheme-handler/local"));
        assert_eq!(
            handler_id("x-scheme-handler/local").as_deref(),
            Some("system.desktop")
        );
        assert!(before.app("profile.desktop").is_some());
        assert_eq!(
            before.handlers["text/html"].as_deref(),
            Some("system.desktop")
        );
        assert!(before.mixed(&target));
        assert_eq!(before.current(&target), None);
        set_default(&target, "profile.desktop")?;
        let saved = fs::read_to_string(&user)?;
        assert!(saved.contains("# keep this"));
        assert!(saved.contains("text/plain=system.desktop"));
        assert!(saved.contains("text/html=profile.desktop;system.desktop;"));
        assert!(saved.contains("text/html=other.desktop;"));
        assert!(!fs::read_to_string(&desktop)?.contains("https"));
        assert_eq!(load().current(&target), Some("profile.desktop"));
        fs::write(&desktop, "invalid config")?;
        assert!(set_default(&target, "system.desktop").is_err());
        assert_eq!(fs::read_to_string(&user)?, saved);

        let terminals = config.join("xdg-terminals.list");
        fs::write(&terminals, "# fallback\nold.desktop\nterm.desktop\n")?;
        assert!(set_default(&Target::Terminal, "system.desktop").is_err());
        set_default(&Target::Terminal, "term.desktop")?;
        assert_eq!(
            fs::read_to_string(terminals)?,
            "term.desktop\n# fallback\nold.desktop\n"
        );
        assert_eq!(load().terminal.as_deref(), Some("term.desktop"));
        Ok(())
    }
}
