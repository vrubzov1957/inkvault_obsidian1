use async_channel::{Receiver, bounded};
use std::{collections::BTreeSet, process::Command, thread};

pub struct FontCatalogWorker {
    pub results: Receiver<Result<Vec<String>, String>>,
}

impl FontCatalogWorker {
    pub fn spawn(seed: Vec<String>) -> Self {
        let (tx, rx) = bounded(1);
        thread::Builder::new()
            .name("inkvault-font-catalog".into())
            .spawn(move || {
                let result = discover_installed_fonts(seed);
                let _ = tx.send_blocking(result);
            })
            .expect("failed to start font catalog worker");
        Self { results: rx }
    }
}

fn discover_installed_fonts(seed: Vec<String>) -> Result<Vec<String>, String> {
    let mut names = seed
        .into_iter()
        .filter(|name| !name.trim().is_empty())
        .collect::<BTreeSet<_>>();

    #[cfg(target_os = "macos")]
    {
        let output = Command::new("system_profiler")
            .args(["SPFontsDataType", "-detailLevel", "full"])
            .env("LC_ALL", "C")
            .output()
            .map_err(|error| format!("Could not enumerate installed fonts: {error}"))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let trimmed = line.trim();
            if let Some(name) = trimmed.strip_prefix("Family: ")
                && !name.trim().is_empty()
            {
                names.insert(name.trim().to_owned());
            }
        }
    }

    #[cfg(target_os = "linux")]
    {
        let output = Command::new("fc-list")
            .arg("--format=%{family}\n")
            .env("LC_ALL", "C")
            .output()
            .map_err(|error| format!("Could not enumerate installed fonts: {error}"))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            for family in line.split(',') {
                let family = family.trim();
                if !family.is_empty() {
                    names.insert(family.to_owned());
                }
            }
        }
    }

    #[cfg(target_os = "windows")]
    {
        let script = r#"Get-ItemProperty 'HKLM:\SOFTWARE\Microsoft\Windows NT\CurrentVersion\Fonts' | Get-Member -MemberType NoteProperty | Select-Object -ExpandProperty Name"#;
        let output = Command::new("powershell")
            .args(["-NoProfile", "-NonInteractive", "-Command", script])
            .output()
            .map_err(|error| format!("Could not enumerate installed fonts: {error}"))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).trim().to_owned());
        }
        let text = String::from_utf8_lossy(&output.stdout);
        for line in text.lines() {
            let name = line
                .trim()
                .trim_end_matches(" (TrueType)")
                .trim_end_matches(" (OpenType)")
                .trim();
            if !name.is_empty() {
                names.insert(name.to_owned());
            }
        }
    }

    let mut names = names.into_iter().collect::<Vec<_>>();
    names.sort_by_key(|name| name.to_lowercase());
    names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
    Ok(names)
}
