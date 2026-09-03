use crate::VaultRelativePath;
use atomic_write_file::AtomicWriteFile;
use directories::ProjectDirs;
use serde::{Deserialize, Serialize};
use std::{
    fs,
    io::Write,
    path::{Path, PathBuf},
};

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct AppSettings {
    pub schema: u32,
    pub theme: String,
    pub font_size: f32,
    pub sidebar_width: f32,
    pub last_vault: Option<PathBuf>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            schema: 1,
            theme: "dark".into(),
            font_size: 16.0,
            sidebar_width: 360.0,
            last_vault: None,
        }
    }
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
pub struct VaultSession {
    pub schema: u32,
    pub open_tabs: Vec<VaultRelativePath>,
    pub active_tab: Option<VaultRelativePath>,
    pub expanded_folders: Vec<VaultRelativePath>,
}

pub fn config_dir() -> Option<PathBuf> {
    ProjectDirs::from("io", "inkvault", "InkVault").map(|dirs| dirs.config_dir().to_path_buf())
}

pub fn load_settings() -> AppSettings {
    config_dir()
        .and_then(|dir| fs::read(dir.join("settings.json")).ok())
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .filter(|settings: &AppSettings| settings.schema == 1)
        .unwrap_or_default()
}

pub fn save_settings(settings: &AppSettings) -> std::io::Result<()> {
    let Some(dir) = config_dir() else {
        return Ok(());
    };
    fs::create_dir_all(&dir)?;
    write_json_atomic(&dir.join("settings.json"), settings)
}

pub fn load_vault_session(cache_dir: &Path) -> VaultSession {
    fs::read(cache_dir.join("session.json"))
        .ok()
        .and_then(|bytes| serde_json::from_slice(&bytes).ok())
        .filter(|session: &VaultSession| session.schema == 1)
        .unwrap_or(VaultSession {
            schema: 1,
            ..VaultSession::default()
        })
}

pub fn save_vault_session(cache_dir: &Path, session: &VaultSession) -> std::io::Result<()> {
    fs::create_dir_all(cache_dir)?;
    write_json_atomic(&cache_dir.join("session.json"), session)
}

fn write_json_atomic(path: &Path, value: &impl Serialize) -> std::io::Result<()> {
    let bytes = serde_json::to_vec_pretty(value).map_err(std::io::Error::other)?;
    let mut file = AtomicWriteFile::open(path)?;
    file.write_all(&bytes)?;
    file.write_all(b"\n")?;
    file.commit()
}
