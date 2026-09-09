use super::manifest::PluginManifest;
use inkvault_core::session::config_dir;
use std::{
    fs,
    io::{self, Read, Write},
    path::{Path, PathBuf},
    process,
    time::{SystemTime, UNIX_EPOCH},
};
use thiserror::Error;

const MAX_COMPONENT_BYTES: u64 = 32 * 1024 * 1024;
const MAX_MANIFEST_BYTES: u64 = 64 * 1024;
const MAX_ICON_BYTES: u64 = 64 * 1024;
const ENABLED_MARKER: &str = ".enabled";
const MANIFEST_NAME: &str = "plugin.toml";
const COMPONENT_NAME: &str = "component.wasm";
const ICON_NAME: &str = "icon.svg";

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct InstalledPlugin {
    pub manifest: PluginManifest,
    pub component_path: PathBuf,
    pub icon_path: Option<PathBuf>,
    pub enabled: bool,
}

#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct PluginCatalog {
    pub plugins: Vec<InstalledPlugin>,
    pub warnings: Vec<String>,
}

impl PluginCatalog {
    pub fn enabled_command(
        &self,
        plugin_id: &str,
        command_id: &str,
    ) -> Option<(&InstalledPlugin, &super::manifest::PluginCommand)> {
        let plugin = self
            .plugins
            .iter()
            .find(|plugin| plugin.enabled && plugin.manifest.id == plugin_id)?;
        let command = plugin
            .manifest
            .commands
            .iter()
            .find(|command| command.id == command_id)?;
        Some((plugin, command))
    }

    pub fn rail_commands(
        &self,
    ) -> impl Iterator<Item = (&InstalledPlugin, &super::manifest::PluginCommand)> {
        self.plugins
            .iter()
            .filter(|plugin| plugin.enabled)
            .flat_map(|plugin| {
                plugin
                    .manifest
                    .commands
                    .iter()
                    .filter(|command| command.activity_rail)
                    .map(move |command| (plugin, command))
            })
    }

    pub fn enabled_tts_providers(
        &self,
    ) -> impl Iterator<Item = (&InstalledPlugin, &super::manifest::PluginTtsProvider)> {
        self.plugins
            .iter()
            .filter(|plugin| plugin.enabled)
            .flat_map(|plugin| {
                plugin
                    .manifest
                    .tts_providers
                    .iter()
                    .map(move |provider| (plugin, provider))
            })
    }

    pub fn enabled_tts_provider(
        &self,
        plugin_id: &str,
        provider_id: &str,
    ) -> Option<(&InstalledPlugin, &super::manifest::PluginTtsProvider)> {
        let plugin = self
            .plugins
            .iter()
            .find(|plugin| plugin.enabled && plugin.manifest.id == plugin_id)?;
        let provider = plugin
            .manifest
            .tts_providers
            .iter()
            .find(|provider| provider.id == provider_id)?;
        Some((plugin, provider))
    }
}

#[derive(Clone, Debug)]
pub struct PluginStore {
    root: PathBuf,
}

#[derive(Debug, Error)]
pub enum PluginStoreError {
    #[error("plugin path is not allowed: {0}")]
    InvalidSource(String),
    #[error("plugin manifest is missing beside the selected component")]
    MissingManifest,
    #[error("plugin package has no unique .wasm component")]
    MissingComponent,
    #[error("plugin component exceeds the 32 MiB local-install limit")]
    ComponentTooLarge,
    #[error("plugin component does not start with the WebAssembly magic bytes")]
    InvalidComponent,
    #[error("plugin SVG illustration exceeds the 64 KiB local-install limit")]
    IconTooLarge,
    #[error("plugin SVG illustration is not accepted: {0}")]
    InvalidIcon(String),
    #[error("manifest validation failed: {0}")]
    Manifest(String),
    #[error("plugin `{0}` is not installed")]
    NotInstalled(String),
    #[error("plugin `{0}` is already installed; remove it before installing new bytes")]
    AlreadyInstalled(String),
    #[error("plugin filesystem operation failed: {0}")]
    Io(#[from] io::Error),
}

impl PluginStore {
    #[must_use]
    pub fn system() -> Self {
        let root = config_dir()
            .unwrap_or_else(|| std::env::temp_dir().join("inkvault"))
            .join("plugins")
            .join("installed");
        Self { root }
    }

    #[cfg(test)]
    #[must_use]
    fn new(root: PathBuf) -> Self {
        Self { root }
    }

    pub fn discover(&self) -> PluginCatalog {
        let mut catalog = PluginCatalog::default();
        let Ok(entries) = fs::read_dir(&self.root) else {
            return catalog;
        };
        let mut directories = entries.flatten().collect::<Vec<_>>();
        directories.sort_by_key(|entry| entry.file_name());
        for entry in directories {
            let path = entry.path();
            let Ok(metadata) = fs::symlink_metadata(&path) else {
                continue;
            };
            if !metadata.is_dir() || metadata.file_type().is_symlink() {
                continue;
            }
            match self.read_installed(&path) {
                Ok(plugin) => catalog.plugins.push(plugin),
                Err(error) => catalog
                    .warnings
                    .push(format!("{}: {error}", path.display())),
            }
        }
        catalog
    }

    pub fn install(&self, selected: &Path) -> Result<InstalledPlugin, PluginStoreError> {
        reject_symlink(selected)?;
        let (manifest_path, component_path) = locate_source(selected)?;
        reject_symlink(&manifest_path)?;
        reject_symlink(&component_path)?;

        let manifest_meta = fs::metadata(&manifest_path)?;
        if !manifest_meta.is_file() || manifest_meta.len() > MAX_MANIFEST_BYTES {
            return Err(PluginStoreError::InvalidSource(
                "plugin.toml must be a regular file no larger than 64 KiB".into(),
            ));
        }
        let manifest_bytes = read_bounded(&manifest_path, MAX_MANIFEST_BYTES)?;
        let manifest = PluginManifest::parse(&manifest_bytes)
            .map_err(|error| PluginStoreError::Manifest(error.to_string()))?;
        validate_component_file(&component_path)?;
        let icon_path = manifest.icon.as_ref().map(|icon| {
            manifest_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(icon)
        });
        if let Some(icon_path) = icon_path.as_deref() {
            reject_symlink(icon_path)?;
            validate_icon_file(icon_path)?;
        }

        fs::create_dir_all(&self.root)?;
        let final_dir = self.root.join(&manifest.id);
        if final_dir.exists() {
            return Err(PluginStoreError::AlreadyInstalled(manifest.id));
        }
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let staging = self.root.join(format!(
            ".install-{}-{}-{nonce}",
            process::id(),
            manifest.id
        ));
        if staging.exists() {
            fs::remove_dir_all(&staging)?;
        }
        fs::create_dir(&staging)?;
        let install_result = (|| -> Result<(), PluginStoreError> {
            write_new_file(&staging.join(MANIFEST_NAME), &manifest_bytes)?;
            copy_bounded(&component_path, &staging.join(COMPONENT_NAME))?;
            if let Some(icon_path) = icon_path.as_deref() {
                copy_bounded_to(icon_path, &staging.join(ICON_NAME), MAX_ICON_BYTES)?;
            }
            // Installation is intentionally fail-closed: new bytes are disabled until the
            // foreground enable flow validates the exact installed component against the
            // supported WIT world. Existing package bytes are immutable; replacement requires
            // an explicit remove followed by a new install.
            fs::rename(&staging, &final_dir)?;
            Ok(())
        })();
        if staging.exists() {
            let _ = fs::remove_dir_all(&staging);
        }
        install_result?;
        self.read_installed(&final_dir)
    }

    pub fn set_enabled(&self, plugin_id: &str, enabled: bool) -> Result<(), PluginStoreError> {
        let dir = self.checked_plugin_dir(plugin_id)?;
        let plugin = self
            .read_installed(&dir)
            .map_err(|_| PluginStoreError::NotInstalled(plugin_id.to_owned()))?;
        if plugin.manifest.id != plugin_id {
            return Err(PluginStoreError::NotInstalled(plugin_id.to_owned()));
        }
        let marker = dir.join(ENABLED_MARKER);
        if enabled {
            if !marker.exists() {
                write_new_file(&marker, b"enabled\n")?;
            }
        } else if marker.exists() {
            fs::remove_file(marker)?;
        }
        Ok(())
    }

    pub fn uninstall(&self, plugin_id: &str) -> Result<(), PluginStoreError> {
        let dir = self.checked_plugin_dir(plugin_id)?;
        let plugin = self
            .read_installed(&dir)
            .map_err(|_| PluginStoreError::NotInstalled(plugin_id.to_owned()))?;
        if plugin.manifest.id != plugin_id {
            return Err(PluginStoreError::NotInstalled(plugin_id.to_owned()));
        }
        let nonce = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .map_or(0, |duration| duration.as_nanos());
        let removing = self
            .root
            .join(format!(".remove-{}-{}-{nonce}", process::id(), plugin_id));
        fs::rename(&dir, &removing)?;
        fs::remove_dir_all(removing)?;
        Ok(())
    }

    fn checked_plugin_dir(&self, plugin_id: &str) -> Result<PathBuf, PluginStoreError> {
        if !is_store_plugin_id(plugin_id) {
            return Err(PluginStoreError::InvalidSource(
                "plugin id is not a safe installed-package identifier".into(),
            ));
        }
        Ok(self.root.join(plugin_id))
    }

    fn read_installed(&self, dir: &Path) -> Result<InstalledPlugin, PluginStoreError> {
        let manifest_path = dir.join(MANIFEST_NAME);
        let component_path = dir.join(COMPONENT_NAME);
        reject_symlink(&manifest_path)?;
        reject_symlink(&component_path)?;
        let manifest = PluginManifest::parse(&read_bounded(&manifest_path, MAX_MANIFEST_BYTES)?)
            .map_err(|error| PluginStoreError::Manifest(error.to_string()))?;
        if dir.file_name().and_then(|name| name.to_str()) != Some(manifest.id.as_str()) {
            return Err(PluginStoreError::Manifest(
                "installed directory does not match plugin id".into(),
            ));
        }
        validate_component_file(&component_path)?;
        let icon_path = manifest.icon.as_ref().map(|_| dir.join(ICON_NAME));
        if let Some(icon_path) = icon_path.as_deref() {
            reject_symlink(icon_path)?;
            validate_icon_file(icon_path)?;
        }
        Ok(InstalledPlugin {
            manifest,
            component_path,
            icon_path,
            enabled: dir.join(ENABLED_MARKER).is_file(),
        })
    }
}

fn locate_source(selected: &Path) -> Result<(PathBuf, PathBuf), PluginStoreError> {
    let metadata = fs::metadata(selected)?;
    if metadata.is_file() {
        if selected.extension().and_then(|value| value.to_str()) != Some("wasm") {
            return Err(PluginStoreError::InvalidSource(
                "select a compiled .wasm component or a package directory".into(),
            ));
        }
        let manifest = selected.parent().map(|parent| parent.join(MANIFEST_NAME));
        let Some(manifest) = manifest.filter(|path| path.is_file()) else {
            return Err(PluginStoreError::MissingManifest);
        };
        return Ok((manifest, selected.to_path_buf()));
    }
    if !metadata.is_dir() {
        return Err(PluginStoreError::InvalidSource(
            "selected path is neither a file nor directory".into(),
        ));
    }
    let manifest = selected.join(MANIFEST_NAME);
    if !manifest.is_file() {
        return Err(PluginStoreError::MissingManifest);
    }
    let mut components = fs::read_dir(selected)?
        .filter_map(Result::ok)
        .map(|entry| entry.path())
        .filter(|path| path.extension().and_then(|value| value.to_str()) == Some("wasm"))
        .collect::<Vec<_>>();
    components.sort();
    if components.len() != 1 {
        return Err(PluginStoreError::MissingComponent);
    }
    Ok((manifest, components.remove(0)))
}

fn reject_symlink(path: &Path) -> Result<(), PluginStoreError> {
    let metadata = fs::symlink_metadata(path)?;
    if metadata.file_type().is_symlink() {
        return Err(PluginStoreError::InvalidSource(format!(
            "symlinks are not accepted: {}",
            path.display()
        )));
    }
    Ok(())
}

fn validate_component_file(path: &Path) -> Result<(), PluginStoreError> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(PluginStoreError::InvalidSource(format!(
            "component is not a regular file: {}",
            path.display()
        )));
    }
    if metadata.len() > MAX_COMPONENT_BYTES {
        return Err(PluginStoreError::ComponentTooLarge);
    }
    let mut file = fs::File::open(path)?;
    let mut magic = [0u8; 4];
    file.read_exact(&mut magic)?;
    if magic != *b"\0asm" {
        return Err(PluginStoreError::InvalidComponent);
    }
    Ok(())
}

fn validate_icon_file(path: &Path) -> Result<(), PluginStoreError> {
    let metadata = fs::metadata(path)?;
    if !metadata.is_file() {
        return Err(PluginStoreError::InvalidIcon(format!(
            "not a regular file: {}",
            path.display()
        )));
    }
    if metadata.len() > MAX_ICON_BYTES {
        return Err(PluginStoreError::IconTooLarge);
    }
    let bytes = read_bounded(path, MAX_ICON_BYTES)?;
    validate_icon_bytes(&bytes)
}

pub(crate) fn validate_icon_bytes(bytes: &[u8]) -> Result<(), PluginStoreError> {
    let text = std::str::from_utf8(bytes)
        .map_err(|_| PluginStoreError::InvalidIcon("SVG must be UTF-8".into()))?;
    let lower = text.to_ascii_lowercase();
    if !lower.contains("<svg") {
        return Err(PluginStoreError::InvalidIcon(
            "document has no <svg> root".into(),
        ));
    }
    const FORBIDDEN: &[&str] = &[
        "<script",
        "<image",
        "<foreignobject",
        "<iframe",
        "<object",
        "<embed",
        "<style",
        "href=",
        "url(",
        "@import",
        "<!entity",
        "<?xml-stylesheet",
        "onload=",
        "onclick=",
        "onerror=",
    ];
    if let Some(token) = FORBIDDEN.iter().find(|token| lower.contains(**token)) {
        return Err(PluginStoreError::InvalidIcon(format!(
            "forbidden SVG construct `{token}`"
        )));
    }
    Ok(())
}

fn read_bounded(path: &Path, max: u64) -> Result<Vec<u8>, PluginStoreError> {
    let metadata = fs::metadata(path)?;
    if metadata.len() > max {
        return Err(PluginStoreError::InvalidSource(format!(
            "{} exceeds the package size limit",
            path.display()
        )));
    }
    Ok(fs::read(path)?)
}

fn copy_bounded(source: &Path, destination: &Path) -> Result<(), PluginStoreError> {
    copy_bounded_to(source, destination, MAX_COMPONENT_BYTES)?;
    if fs::metadata(destination)?.len() > MAX_COMPONENT_BYTES {
        return Err(PluginStoreError::ComponentTooLarge);
    }
    Ok(())
}

fn copy_bounded_to(
    source: &Path,
    destination: &Path,
    max_bytes: u64,
) -> Result<(), PluginStoreError> {
    let metadata = fs::metadata(source)?;
    if metadata.len() > max_bytes {
        return if max_bytes == MAX_ICON_BYTES {
            Err(PluginStoreError::IconTooLarge)
        } else {
            Err(PluginStoreError::ComponentTooLarge)
        };
    }
    let reader = fs::File::open(source)?;
    let mut writer = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(destination)?;
    io::copy(&mut reader.take(max_bytes + 1), &mut writer)?;
    writer.flush()?;
    writer.sync_all()?;
    if fs::metadata(destination)?.len() > max_bytes {
        return if max_bytes == MAX_ICON_BYTES {
            Err(PluginStoreError::IconTooLarge)
        } else {
            Err(PluginStoreError::ComponentTooLarge)
        };
    }
    Ok(())
}

fn write_new_file(path: &Path, bytes: &[u8]) -> Result<(), PluginStoreError> {
    let mut file = fs::OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(path)?;
    file.write_all(bytes)?;
    file.flush()?;
    file.sync_all()?;
    Ok(())
}

fn is_store_plugin_id(value: &str) -> bool {
    let bytes = value.as_bytes();
    if bytes.is_empty() || value.contains("..") {
        return false;
    }
    let edge_ok = |byte: u8| byte.is_ascii_lowercase() || byte.is_ascii_digit();
    edge_ok(bytes[0])
        && edge_ok(*bytes.last().expect("checked non-empty"))
        && bytes.iter().all(|byte| {
            byte.is_ascii_lowercase() || byte.is_ascii_digit() || matches!(byte, b'.' | b'_' | b'-')
        })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn manifest() -> &'static [u8] {
        br#"id = "example.clean"
name = "Cleaner"
version = "0.1.0"
api = "inkvault:document-transform@0.1.0"
kind = "wasm-component"
[[commands]]
id = "clean.normalize"
title = "Normalize"
kind = "document-transform"
activity-rail = true
"#
    }

    #[test]
    fn install_enable_disable_and_uninstall_round_trip() {
        let root = std::env::temp_dir().join(format!(
            "inkvault-plugin-store-test-{}-{}",
            process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let source = root.join("source");
        let installed = root.join("installed");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join(MANIFEST_NAME), manifest()).unwrap();
        fs::write(source.join("clean.wasm"), b"\0asmfake-component").unwrap();
        let store = PluginStore::new(installed);
        let plugin = store.install(&source.join("clean.wasm")).unwrap();
        assert!(!plugin.enabled);
        store.set_enabled("example.clean", true).unwrap();
        assert!(store.discover().plugins[0].enabled);
        store.set_enabled("example.clean", false).unwrap();
        assert!(!store.discover().plugins[0].enabled);
        store.uninstall("example.clean").unwrap();
        assert!(store.discover().plugins.is_empty());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn install_copies_declared_svg_illustration_into_immutable_store() {
        let root = std::env::temp_dir().join(format!(
            "inkvault-plugin-store-icon-test-{}-{}",
            process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let source = root.join("source");
        let installed = root.join("installed");
        fs::create_dir_all(&source).unwrap();
        let manifest = String::from_utf8(manifest().to_vec()).unwrap().replace(
            "version = \"0.1.0\"\n",
            "version = \"0.1.0\"\nicon = \"spark.svg\"\ncolor = \"#A78BFA\"\n",
        );
        fs::write(source.join(MANIFEST_NAME), manifest).unwrap();
        fs::write(
            source.join("spark.svg"),
            br#"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 24 24"><path stroke="currentColor" d="M4 12h16"/></svg>"#,
        )
        .unwrap();
        fs::write(source.join("clean.wasm"), b"\0asmfake-component").unwrap();

        let store = PluginStore::new(installed.clone());
        let plugin = store.install(&source).unwrap();
        assert_eq!(plugin.manifest.icon.as_deref(), Some("spark.svg"));
        assert_eq!(
            plugin.icon_path,
            Some(installed.join("example.clean").join(ICON_NAME))
        );
        assert!(installed.join("example.clean").join(ICON_NAME).is_file());
        fs::write(source.join("spark.svg"), b"<svg/>").unwrap();
        assert_ne!(
            fs::read(source.join("spark.svg")).unwrap(),
            fs::read(installed.join("example.clean").join(ICON_NAME)).unwrap()
        );
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn install_rejects_svg_with_external_or_active_content() {
        let root = std::env::temp_dir().join(format!(
            "inkvault-plugin-store-icon-policy-test-{}-{}",
            process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let source = root.join("source");
        fs::create_dir_all(&source).unwrap();
        let manifest = String::from_utf8(manifest().to_vec()).unwrap().replace(
            "version = \"0.1.0\"\n",
            "version = \"0.1.0\"\nicon = \"spark.svg\"\n",
        );
        fs::write(source.join(MANIFEST_NAME), manifest).unwrap();
        fs::write(
            source.join("spark.svg"),
            br#"<svg xmlns="http://www.w3.org/2000/svg"><image href="https://example.com/a.png"/></svg>"#,
        )
        .unwrap();
        fs::write(source.join("clean.wasm"), b"\0asmfake-component").unwrap();
        let store = PluginStore::new(root.join("installed"));
        assert!(matches!(
            store.install(&source),
            Err(PluginStoreError::InvalidIcon(_))
        ));
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn installed_bytes_are_immutable_until_the_plugin_is_removed() {
        let root = std::env::temp_dir().join(format!(
            "inkvault-plugin-store-reinstall-test-{}-{}",
            process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let source = root.join("source");
        let installed = root.join("installed");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join(MANIFEST_NAME), manifest()).unwrap();
        let component = source.join("clean.wasm");
        fs::write(&component, b"\0asmfirst-component").unwrap();
        let store = PluginStore::new(installed);

        store.install(&component).unwrap();
        store.set_enabled("example.clean", true).unwrap();
        assert!(store.discover().plugins[0].enabled);

        fs::write(&component, b"\0asmreplacement-component").unwrap();
        assert!(matches!(
            store.install(&component),
            Err(PluginStoreError::AlreadyInstalled(id)) if id == "example.clean"
        ));
        assert!(store.discover().plugins[0].enabled);
        let _ = fs::remove_dir_all(root);
    }

    #[cfg(unix)]
    #[test]
    fn install_rejects_symlinked_selected_component() {
        use std::os::unix::fs::symlink;

        let root = std::env::temp_dir().join(format!(
            "inkvault-plugin-store-symlink-test-{}-{}",
            process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let source = root.join("source");
        let installed = root.join("installed");
        fs::create_dir_all(&source).unwrap();
        fs::write(source.join(MANIFEST_NAME), manifest()).unwrap();
        let component = source.join("clean.wasm");
        fs::write(&component, b"\0asmreal-component").unwrap();
        let link = source.join("linked.wasm");
        symlink(&component, &link).unwrap();

        let store = PluginStore::new(installed);
        assert!(matches!(
            store.install(&link),
            Err(PluginStoreError::InvalidSource(_))
        ));
        assert!(store.discover().plugins.is_empty());
        let _ = fs::remove_dir_all(root);
    }

    #[test]
    fn store_operations_reject_path_like_plugin_ids() {
        let root = std::env::temp_dir().join(format!(
            "inkvault-plugin-store-path-test-{}-{}",
            process::id(),
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let store = PluginStore::new(root.clone());
        assert!(matches!(
            store.set_enabled("../escape", true),
            Err(PluginStoreError::InvalidSource(_))
        ));
        assert!(matches!(
            store.uninstall("escape/child"),
            Err(PluginStoreError::InvalidSource(_))
        ));
        let _ = fs::remove_dir_all(root);
    }
}
