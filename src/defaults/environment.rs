use std::{env, path::Path};

use anyhow::{Context, Result, ensure};
use gio::glib;

use super::{Target, read_config, write_config};
use crate::transaction::Transaction;

const OVERRIDES: &str = "environment.d/99-twck.conf";
const HEADER: &str = "# Preferred applications managed by Twck";

pub fn variables(target: &Target) -> &'static [&'static str] {
    match target {
        Target::Terminal => &["TERMINAL"],
        Target::Types(types) => {
            for mime in types {
                match mime.as_str() {
                    "x-scheme-handler/http" | "x-scheme-handler/https" => return &["BROWSER"],
                    "inode/directory" => return &["EXPLORER"],
                    "text/plain" => return &["EDITOR", "VISUAL"],
                    _ => {}
                }
            }
            &[]
        }
    }
}

#[derive(Clone)]
pub struct Variable {
    pub key: &'static str,
    pub session: Option<String>,
    pub saved: Option<String>,
}

impl Variable {
    pub fn load(key: &'static str) -> Result<Self> {
        Self::read(&glib::user_config_dir(), key)
    }

    fn read(config: &Path, key: &'static str) -> Result<Self> {
        ensure!(
            matches!(
                key,
                "BROWSER" | "TERMINAL" | "EXPLORER" | "EDITOR" | "VISUAL"
            ),
            "Unknown variable"
        );
        let path = config.join(OVERRIDES);
        let saved = override_value(&read_config(&path)?, key)
            .with_context(|| format!("Cannot read Twck overrides in {}", path.display()))?;
        Ok(Self {
            key,
            session: env::var(key).ok().filter(|value| !value.is_empty()),
            saved,
        })
    }

    // A different value can mean a pending login or a session override.
    // The inherited environment alone cannot identify which one.
    pub fn differs_from_session(&self) -> bool {
        self.saved.is_some() && self.saved != self.session
    }

    pub fn save(&self, command: Option<&str>) -> Result<Self> {
        self.write(&glib::user_config_dir(), command)
    }

    fn write(&self, config: &Path, command: Option<&str>) -> Result<Self> {
        let path = config.join(OVERRIDES);
        let old = read_config(&path)?;
        let key = self.key;
        ensure!(
            override_value(&old, key)? == self.saved,
            "The override changed. Reopen ${key} to refresh it."
        );
        let mut tx = Transaction::default();
        let mut lines = vec![HEADER.to_owned()];
        let prefix = format!("{key}=");
        lines.extend(
            old.lines()
                .skip(1)
                .filter(|line| !line.starts_with(&prefix))
                .map(str::to_owned),
        );
        if let Some(command) = command {
            let encoded = encode(command)?;
            lines.push(format!("{key}={encoded}"));
        }
        if lines.len() == 1 {
            tx.remove(&path)?;
        } else {
            write_config(&mut tx, &path, &format!("{}\n", lines.join("\n")))?;
        }

        let updated = Self::read(config, key)?;
        tx.commit();
        Ok(updated)
    }
}

// For single-line strings JSON and environment.d share the same double-quote
// and backslash escapes. environment.d additionally expands dollar signs.
fn encode(command: &str) -> Result<String> {
    ensure!(
        !command.trim().is_empty() && !command.chars().any(char::is_control),
        "Enter a command on one line"
    );
    Ok(serde_json::to_string(&command.replace('$', "$$"))?)
}

fn override_value(text: &str, key: &str) -> Result<Option<String>> {
    if text.is_empty() {
        return Ok(None);
    }
    let mut lines = text.lines();
    ensure!(
        lines.next() == Some(HEADER),
        "The file belongs to another configuration"
    );
    let mut saved = None;
    for line in lines {
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let (name, encoded) = line.split_once('=').context("Invalid assignment")?;
        let value = serde_json::from_str::<String>(encoded)?.replace("$$", "$");
        ensure!(encode(&value)? == encoded, "Unexpected quoting in {name}");
        if name == key {
            ensure!(saved.is_none(), "Duplicate {key} assignment");
            saved = Some(value);
        }
    }
    Ok(saved)
}

// Offer an editable command, never run it. Remove desktop field codes and
// Flatpak's file forwarding markers while preserving app IDs and fixed flags.
pub fn launcher_command(exec: &str) -> Option<String> {
    let mut words = shell_words::split(exec).ok()?;
    words.retain(|word| {
        !matches!(
            word.as_str(),
            "%f" | "%F" | "%u" | "%U" | "%i" | "%c" | "%k" | "@@" | "@@u" | "--file-forwarding"
        )
    });
    for word in &mut words {
        if word.replace("%%", "").contains('%') || word.chars().any(char::is_control) {
            return None;
        }
        *word = word.replace("%%", "%");
    }
    (!words.is_empty()).then(|| shell_words::join(words))
}

#[cfg(test)]
mod tests {
    use std::fs;

    use super::*;

    #[test]
    fn overrides_round_trip_and_can_be_removed_individually() -> Result<()> {
        let home = tempfile::tempdir()?;
        let root = home.path();
        let other = root.join("environment.d/10-preferred-apps.conf");
        fs::create_dir_all(other.parent().unwrap())?;
        fs::write(&other, "BROWSER=zen\n")?;
        let browser = Variable::read(root, "BROWSER")?;
        let editor = Variable::read(root, "EDITOR")?;
        let command = r#""/opt/Browser Beta" --profile="work" $HOME a\b"#;
        let saved = browser.write(root, Some(command))?;
        assert_eq!(saved.saved.as_deref(), Some(command));
        assert!(fs::read_to_string(root.join(OVERRIDES))?.contains("$$HOME"));
        assert!(browser.write(root, Some("stale")).is_err());
        let editor = editor.write(root, Some("zed --wait"))?;
        saved.write(root, None)?;
        assert_eq!(Variable::read(root, "BROWSER")?.saved, None);
        assert_eq!(
            Variable::read(root, "EDITOR")?.saved.as_deref(),
            Some("zed --wait")
        );
        editor.write(root, None)?;
        assert!(!root.join(OVERRIDES).exists());
        assert_eq!(fs::read_to_string(other)?, "BROWSER=zen\n");
        Ok(())
    }

    #[test]
    fn compares_saved_command_with_the_inherited_environment() {
        let mut editor = Variable {
            key: "EDITOR",
            session: Some("zed".into()),
            saved: None,
        };
        assert!(!editor.differs_from_session());
        editor.saved = Some("zed --wait".into());
        assert!(editor.differs_from_session());
        editor.session = None;
        assert!(editor.differs_from_session());
        editor.session = editor.saved.clone();
        assert!(!editor.differs_from_session());
    }

    #[test]
    fn rejects_invalid_commands_and_foreign_configuration() -> Result<()> {
        let home = tempfile::tempdir()?;
        let root = home.path();
        let terminal = Variable::read(root, "TERMINAL")?;
        for invalid in [" ", "foot\nEDITOR=test", "foot\r", "foot\0"] {
            assert!(terminal.write(root, Some(invalid)).is_err());
        }
        let path = root.join(OVERRIDES);
        fs::create_dir_all(path.parent().unwrap())?;
        fs::write(&path, "PATH=/etc\n")?;
        assert!(terminal.write(root, Some("foot")).is_err());
        assert_eq!(fs::read_to_string(path)?, "PATH=/etc\n");
        assert!(Variable::read(root, "PATH").is_err());
        Ok(())
    }

    #[test]
    fn command_suggestions_remove_desktop_placeholders() {
        assert_eq!(
            launcher_command("zen --private %U").as_deref(),
            Some("zen --private")
        );
        assert_eq!(
            launcher_command("/usr/bin/flatpak run --file-forwarding org.app.Browser @@u %u @@")
                .as_deref(),
            Some("/usr/bin/flatpak run org.app.Browser")
        );
        let command = launcher_command(r#""/opt/My Editor" --wait %F"#).unwrap();
        assert_eq!(
            shell_words::split(&command).unwrap(),
            ["/opt/My Editor", "--wait"]
        );
        assert_eq!(launcher_command("app --file=%f"), None);
    }
}
