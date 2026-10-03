use async_channel::{Receiver, bounded};
use std::{collections::BTreeSet, process::Command, thread};

pub const RECOMMENDED_FONT_FAMILIES: &[&str] =
    &["PT Sans", "PT Mono", "Inter", "JetBrains Mono", "Menlo"];

pub fn with_recommended_fonts(mut seed: Vec<String>) -> Vec<String> {
    for family in &mut seed {
        if let Some(canonical) = RECOMMENDED_FONT_FAMILIES
            .iter()
            .find(|candidate| family.eq_ignore_ascii_case(candidate))
        {
            *family = (*canonical).to_owned();
        }
    }
    seed.extend(
        RECOMMENDED_FONT_FAMILIES
            .iter()
            .map(|name| (*name).to_owned()),
    );
    seed.sort_by_key(|name| name.to_lowercase());
    seed.dedup_by(|left, right| left.eq_ignore_ascii_case(right));
    seed
}

pub struct FontCatalogWorker {
    pub results: Receiver<Result<Vec<String>, String>>,
}

impl FontCatalogWorker {
    pub fn spawn(seed: Vec<String>) -> Self {
        let seed = with_recommended_fonts(seed);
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
        let mut command = Command::new("powershell");
        command.args(["-NoProfile", "-NonInteractive", "-Command", script]);
        // Enumeration runs in a background thread at startup; without the flag a terminal window
        // flashes on the user's desktop every time the font picker is opened.
        crate::platform::hide_console_window(&mut command);
        let output = command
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

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bundled_families_are_available_before_platform_discovery() {
        let fonts = with_recommended_fonts(vec!["Custom".into()]);
        for expected in crate::assets::BUNDLED_FONT_FAMILIES {
            assert!(
                fonts.iter().any(|font| font.eq_ignore_ascii_case(expected)),
                "missing {expected}: {fonts:?}"
            );
        }
        assert!(fonts.iter().any(|font| font == "PT Sans"));
        assert!(fonts.iter().any(|font| font == "PT Mono"));

        let normalized = with_recommended_fonts(vec!["pt sans".into(), "pt mono".into()]);
        assert!(normalized.iter().any(|font| font == "PT Sans"));
        assert!(normalized.iter().any(|font| font == "PT Mono"));
    }
}
