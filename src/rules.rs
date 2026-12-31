//! The list of apps to fix, kept in `rules.json`.

use std::path::{Path, PathBuf};
use std::{fs, io};

use serde::{Deserialize, Serialize};

/// Discord, the terminal of VS Code and, in Edge, ChatGPT were seen repeating or losing letters
/// with the Windows keyboard. The other browsers show the same pages.
const DEFAULT: [&str; 9] = [
    "Discord.exe",
    "Code.exe",
    "msedge.exe",
    "chrome.exe",
    "firefox.exe",
    "brave.exe",
    "opera.exe",
    "vivaldi.exe",
    // Cốc Cốc.
    "browser.exe",
];

#[derive(Debug, PartialEq, Serialize, Deserialize)]
struct File {
    apps: Vec<String>,
}

pub struct Rules {
    path: PathBuf,
    pub apps: Vec<String>,
}

impl Rules {
    /// The flag is set when the file could not be read; it is then kept as `rules.json.bad`.
    pub fn load(path: PathBuf) -> (Self, bool) {
        let apps = DEFAULT.map(str::to_owned).to_vec();
        let text = match fs::read_to_string(&path) {
            Ok(text) => text,
            Err(error) => {
                let missing = error.kind() == io::ErrorKind::NotFound;
                return (Self { path, apps }, !missing);
            }
        };
        // Notepad may have put a byte order mark in front.
        match serde_json::from_str::<File>(text.trim_start_matches('\u{feff}')) {
            Ok(file) => (
                Self {
                    path,
                    apps: file.apps,
                },
                false,
            ),
            Err(_) => {
                let _ = fs::rename(&path, path.with_extension("json.bad"));
                (Self { path, apps }, true)
            }
        }
    }

    pub fn contains(&self, app: &str) -> bool {
        self.apps.iter().any(|a| a.eq_ignore_ascii_case(app))
    }

    /// Adds the app, or takes it out when it is listed; `true` when it was added.
    pub fn toggle(&mut self, app: &str) -> io::Result<bool> {
        let before = self.apps.clone();
        let add = !self.contains(app);
        if add {
            self.apps.push(app.to_owned());
        } else {
            self.apps.retain(|a| !a.eq_ignore_ascii_case(app));
        }
        if let Err(error) = save(&self.path, &self.apps) {
            self.apps = before;
            return Err(error);
        }
        Ok(add)
    }
}

fn save(path: &Path, apps: &[String]) -> io::Result<()> {
    if let Some(folder) = path.parent() {
        fs::create_dir_all(folder)?;
    }
    let file = File {
        apps: apps.to_vec(),
    };
    // A crash while writing must not cost the list.
    let new = path.with_extension("json.new");
    fs::write(&new, serde_json::to_string_pretty(&file)?)?;
    fs::rename(new, path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn remembers_the_list_and_keeps_a_broken_file() {
        let folder = std::env::temp_dir().join(format!("vietnamese-fix-{}", std::process::id()));
        let path = folder.join("rules.json");

        let (mut rules, broken) = Rules::load(path.clone());
        assert!(rules.contains("discord.EXE") && !broken);
        assert!(rules.toggle("Zalo.exe").unwrap());
        assert!(!rules.toggle("discord.exe").unwrap());
        let saved = Rules::load(path.clone()).0;
        assert!(saved.contains("Zalo.exe") && !saved.contains("Discord.exe"));

        // An empty list stays empty instead of going back to Discord.
        for app in saved.apps {
            assert!(!rules.toggle(&app).unwrap());
        }
        assert!(Rules::load(path.clone()).0.apps.is_empty());

        fs::write(&path, "{ apps").unwrap();
        let (rules, broken) = Rules::load(path.clone());
        assert!(rules.contains("Discord.exe") && broken);
        assert_eq!(
            fs::read_to_string(folder.join("rules.json.bad")).unwrap(),
            "{ apps"
        );
        fs::remove_dir_all(folder).unwrap();
    }
}
