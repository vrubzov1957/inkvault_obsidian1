//! The profile identity, the shell keys, and the policy each profile applies to them.
//!
//! Three built-in profiles, one persisted identity, and one table. Nothing here reads a preference:
//! the values live in [`resolve`](super::resolve), this file only says *which* rows a profile owns.

use serde::{Deserialize, Deserializer, Serialize, Serializer};

use crate::session::MinimapMode;

/// A built-in shell composition mode.
///
/// `Standard` is the ordinary shell — every row free. `Code` is the Sublime-like editing shell and
/// `Notes` the Simplenote-like list shell; both pin the rows their interaction needs and leave the
/// rest free. The names are neutral on purpose: they describe the composition, not a third-party
/// product's behaviour, which the project does not claim to reproduce pixel for pixel.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub enum ShellProfile {
    #[default]
    Standard,
    Code,
    Notes,
}

/// The persisted id of [`ShellProfile::Standard`].
pub const STANDARD_ID: &str = "standard";
/// The persisted id of [`ShellProfile::Code`].
pub const CODE_ID: &str = "code";
/// The persisted id of [`ShellProfile::Notes`].
pub const NOTES_ID: &str = "notes";

impl ShellProfile {
    /// Every profile, in menu order.
    pub const ALL: [Self; 3] = [Self::Standard, Self::Code, Self::Notes];

    /// The id written to `vault.json`.
    #[must_use]
    pub fn id(self) -> &'static str {
        match self {
            Self::Standard => STANDARD_ID,
            Self::Code => CODE_ID,
            Self::Notes => NOTES_ID,
        }
    }

    /// The label a menu or a Settings row shows.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::Standard => "Standard",
            Self::Code => "Code",
            Self::Notes => "Notes",
        }
    }

    /// Parse a persisted id. Only the exact lowercase ids are recognised; anything else is an
    /// unknown id and stays a string (see [`PersistedShellProfile`]).
    #[must_use]
    pub fn from_id(id: &str) -> Option<Self> {
        match id {
            STANDARD_ID => Some(Self::Standard),
            CODE_ID => Some(Self::Code),
            NOTES_ID => Some(Self::Notes),
            _ => None,
        }
    }
}

/// The profile id exactly as the vault stored it.
///
/// The raw string is kept rather than collapsed into an enum at the serde boundary. A build that
/// meets a profile id it does not know must not destroy it: opening the vault writes metadata
/// (`last_opened_with`, normalisation) and an enum-valued field would serialise that unknown id as
/// `null` or as `standard`, silently changing the reader's choice for every later build that *does*
/// know it. So the unknown id is carried through every unrelated write and replaced only when the
/// reader explicitly selects a profile.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub enum PersistedShellProfile {
    /// No id was stored at all (missing field, or JSON `null`).
    #[default]
    Missing,
    /// One of the built-in ids.
    Known(ShellProfile),
    /// A string this build does not recognise.
    Unknown(String),
}

impl PersistedShellProfile {
    /// Parse a raw id. `None` is a missing/`null` field.
    #[must_use]
    pub fn from_serialized(raw: Option<&str>) -> Self {
        match raw {
            None => Self::Missing,
            Some(id) => match ShellProfile::from_id(id) {
                Some(profile) => Self::Known(profile),
                None => Self::Unknown(id.to_owned()),
            },
        }
    }

    /// The raw id this value must be written back as, or `None` for a missing field.
    #[must_use]
    pub fn raw_id(&self) -> Option<&str> {
        match self {
            Self::Missing => None,
            Self::Known(profile) => Some(profile.id()),
            Self::Unknown(id) => Some(id),
        }
    }

    /// The raw id as an owned `Option<String>`, which is the shape `VaultPresentationSettings`
    /// stores.
    #[must_use]
    pub fn to_serialized(&self) -> Option<String> {
        self.raw_id().map(str::to_owned)
    }

    /// The profile the runtime must use. A missing or unknown id runs as `Standard`; the raw id is
    /// untouched.
    #[must_use]
    pub fn effective(&self) -> ShellProfile {
        match self {
            Self::Known(profile) => *profile,
            Self::Missing | Self::Unknown(_) => ShellProfile::Standard,
        }
    }

    /// Whether the stored id named a profile this build knows. A `false` answer is what raises the
    /// one-time notice at open.
    #[must_use]
    pub fn is_known(&self) -> bool {
        matches!(self, Self::Known(_))
    }
}

impl From<ShellProfile> for PersistedShellProfile {
    fn from(profile: ShellProfile) -> Self {
        Self::Known(profile)
    }
}

impl Serialize for PersistedShellProfile {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self.raw_id() {
            Some(id) => serializer.serialize_some(id),
            None => serializer.serialize_none(),
        }
    }
}

/// Deserialisation is `Option<String>` and then [`PersistedShellProfile::from_serialized`], which is
/// what gives the three behaviours the contract asks for: a missing field and `null` both become
/// [`PersistedShellProfile::Missing`], a known id becomes `Known`, and any other **string** becomes
/// `Unknown(raw)` with the string intact.
///
/// A value that is not a string at all — a number, a bool, an object — fails inside
/// `Option::<String>::deserialize`, so a malformed field is a metadata load error rather than a
/// silent reinterpretation. That is deliberate: the alternative would be to guess which profile the
/// writer meant and then overwrite their file with the guess.
impl<'de> Deserialize<'de> for PersistedShellProfile {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        let raw = Option::<String>::deserialize(deserializer)?;
        Ok(Self::from_serialized(raw.as_deref()))
    }
}

/// One row of the shell composition.
///
/// A fixed enum rather than a string key: the matrix has to be exhaustive, and a compile-time key is
/// what makes "a new row was added but the resolver never mentions it" a build error instead of a
/// row that silently resolves to `false`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ShellKey {
    /// The vault switcher in the topbar.
    VaultSelector,
    /// The application `⋯` menu (Settings, profile selection).
    AppMenu,
    /// The right-hand cluster of the topbar (page, history, Git, focus…).
    DocumentControls,
    /// The navigation-flow tab strip.
    Tabs,
    /// Whether the left sidebar is composed at all.
    SidebarVisible,
    /// Which file surface the sidebar shows.
    FileSurface,
    /// The name-filter inputs: the sidebar's field over the file tree and the flat list, and the
    /// right pane's field over the outline headings (iteration 80, item 4).
    ///
    /// One row for all three: they are one feature — narrow a list of names already on screen — and
    /// the font picker's filter in Settings is deliberately *not* covered by it, because a catalog
    /// the reader cannot narrow is a catalog they have to scroll.
    SidebarFilter,
    /// The panels' action rows: the sidebar's create/sort toolbar and the right pane's mode
    /// switcher (iteration 80, item 4).
    ///
    /// One row rather than two for the same reason the filter row covers three fields: both strips
    /// are a row of small buttons at the edge of a panel, and their functions are reachable
    /// elsewhere when the strip is hidden.
    SidebarActions,
    /// The bottom status bar as a whole.
    StatusBar,
    /// The readouts inside the status bar.
    StatusReadouts,
    /// The right-hand pane.
    RightPane,
    /// The minimap.
    Minimap,
    /// The editor gutter.
    LineNumbers,
    /// The two-line mode of the flat file list.
    FlatTwoLine,
    /// Reveal the active note in the file list.
    FollowActiveFile,
    /// The system spelling underline.
    Spellcheck,
    /// The one-keystroke correction popup.
    CorrectionPopup,
    /// The hover card over a file row — tree, flat list, Git list, header and tab.
    ///
    /// One row for all five surfaces rather than one per surface: the card is a single feature with
    /// a single delay and a single shape, and five rows would ask the reader to answer the same
    /// question five times (iteration 79, item 10).
    FileTooltips,
}

impl ShellKey {
    /// Every row, in the order the Settings surface lists them.
    pub const ALL: [Self; 18] = [
        Self::VaultSelector,
        Self::AppMenu,
        Self::DocumentControls,
        Self::Tabs,
        Self::SidebarVisible,
        Self::FileSurface,
        Self::SidebarFilter,
        Self::SidebarActions,
        Self::StatusBar,
        Self::StatusReadouts,
        Self::RightPane,
        Self::Minimap,
        Self::LineNumbers,
        Self::FlatTwoLine,
        Self::FollowActiveFile,
        Self::Spellcheck,
        Self::CorrectionPopup,
        Self::FileTooltips,
    ];

    /// The label a Settings row shows.
    #[must_use]
    pub fn label(self) -> &'static str {
        match self {
            Self::VaultSelector => "Vault selector",
            Self::AppMenu => "Application menu",
            Self::DocumentControls => "Document controls",
            Self::Tabs => "Tabs",
            Self::SidebarVisible => "Sidebar",
            Self::FileSurface => "File surface",
            Self::SidebarFilter => "Name filter inputs",
            Self::SidebarActions => "Panel action rows",
            Self::StatusBar => "Bottom status bar",
            Self::StatusReadouts => "Status readouts",
            Self::RightPane => "Right pane",
            Self::Minimap => "Minimap",
            Self::LineNumbers => "Line numbers",
            Self::FlatTwoLine => "Two-line file list",
            Self::FollowActiveFile => "Follow active file",
            Self::Spellcheck => "Spellcheck underline",
            Self::CorrectionPopup => "Correction popup",
            Self::FileTooltips => "File hover tooltips",
        }
    }

    /// Whether a [`PrefValue`] of this shape may be written for this key. A wrong shape is a
    /// programming error rather than a user error, so the setter refuses it instead of coercing.
    #[must_use]
    pub fn accepts(self, value: PrefValue) -> bool {
        match self {
            Self::FileSurface => matches!(value, PrefValue::SidebarSurface(_)),
            Self::Minimap => matches!(value, PrefValue::Minimap(_)),
            _ => matches!(value, PrefValue::Bool(_)),
        }
    }
}

/// A sidebar surface the workspace can be showing.
///
/// `FilesTree` and `FlatFiles` are the two *file* surfaces; the other three replace the list
/// temporarily and are the ones a profile may disallow.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SidebarSurface {
    /// The hierarchical file tree.
    FilesTree,
    /// The one-level file list.
    FlatFiles,
    /// The Git changes panel.
    GitChanges,
    /// The vault-wide search results.
    GlobalSearch,
    /// The Read Aloud panel.
    ReadAloud,
}

impl SidebarSurface {
    /// Whether this surface replaces the file list rather than being a file list.
    #[must_use]
    pub fn is_temporary(self) -> bool {
        matches!(
            self,
            Self::GitChanges | Self::GlobalSearch | Self::ReadAloud
        )
    }
}

/// A value a shell row may be set to.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PrefValue {
    Bool(bool),
    Minimap(MinimapMode),
    SidebarSurface(SidebarSurface),
}

impl PrefValue {
    /// The boolean inside, when this is one.
    #[must_use]
    pub fn as_bool(self) -> Option<bool> {
        match self {
            Self::Bool(value) => Some(value),
            Self::Minimap(_) | Self::SidebarSurface(_) => None,
        }
    }
}

/// The per-vault soft overrides for the rows a profile only proposes a default for.
///
/// `Option` because "the reader has not expressed an opinion" and "the reader chose `false`" are
/// different states: the first lets the profile's default apply, the second overrides it. Shared by
/// every profile rather than keyed per profile — one user-level decision is easier to explain than
/// two that can disagree, and switching profile keeps the reader's explicit choice.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct ShellSoftOverrides {
    pub spellcheck: Option<bool>,
    pub correction_popup: Option<bool>,
    /// The hover card over a file row (iteration 79, item 10).
    pub file_tooltips: Option<bool>,
}

impl ShellSoftOverrides {
    /// The override for one soft row, if this key is one and has a value.
    #[must_use]
    pub fn get(&self, key: ShellKey) -> Option<bool> {
        match key {
            ShellKey::Spellcheck => self.spellcheck,
            ShellKey::CorrectionPopup => self.correction_popup,
            ShellKey::FileTooltips => self.file_tooltips,
            _ => None,
        }
    }

    /// Store an override for one soft row. Returns whether the value changed.
    pub fn set(&mut self, key: ShellKey, value: bool) -> bool {
        let slot = match key {
            ShellKey::Spellcheck => &mut self.spellcheck,
            ShellKey::CorrectionPopup => &mut self.correction_popup,
            ShellKey::FileTooltips => &mut self.file_tooltips,
            _ => return false,
        };
        if *slot == Some(value) {
            return false;
        }
        *slot = Some(value);
        true
    }
}

/// How one profile treats one shell row.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyPolicy {
    /// The ordinary preference decides.
    Free,
    /// The profile decides. A write is rejected with [`ShellError::LockedBy`].
    Locked,
    /// The profile supplies a default that an explicit per-vault override beats.
    Soft,
}

/// The policy table. Exhaustive on both axes, so a new profile or a new key cannot be added without
/// deciding what it does.
#[must_use]
pub fn key_policy(profile: ShellProfile, key: ShellKey) -> KeyPolicy {
    use KeyPolicy::{Free, Locked, Soft};
    use ShellKey as K;
    match profile {
        // Standard is the ordinary shell: every row is the reader's. The hover card is the one
        // exception, and only because it is *soft* — the profile supplies "on" and an explicit
        // per-vault choice still wins, so the reader can turn it off without leaving the profile.
        // Locking it here would be a different statement: that Standard has no opinion to change.
        ShellProfile::Standard => match key {
            K::FileTooltips => Soft,
            K::VaultSelector
            | K::AppMenu
            | K::DocumentControls
            | K::Tabs
            | K::SidebarVisible
            | K::FileSurface
            | K::SidebarFilter
            | K::SidebarActions
            | K::StatusBar
            | K::StatusReadouts
            | K::RightPane
            | K::Minimap
            | K::LineNumbers
            | K::FlatTwoLine
            | K::FollowActiveFile
            | K::Spellcheck
            | K::CorrectionPopup => Free,
        },
        ShellProfile::Code => match key {
            K::VaultSelector
            | K::AppMenu
            | K::DocumentControls
            | K::SidebarVisible
            | K::FileSurface
            | K::SidebarFilter
            | K::SidebarActions
            | K::RightPane
            | K::Minimap
            | K::LineNumbers => Locked,
            K::Spellcheck | K::CorrectionPopup | K::FileTooltips => Soft,
            K::Tabs | K::StatusBar | K::StatusReadouts | K::FlatTwoLine | K::FollowActiveFile => {
                Free
            }
        },
        ShellProfile::Notes => match key {
            K::VaultSelector
            | K::AppMenu
            | K::DocumentControls
            | K::Tabs
            | K::SidebarVisible
            | K::FileSurface
            | K::SidebarActions
            | K::StatusBar
            | K::StatusReadouts
            | K::RightPane
            | K::Minimap
            | K::LineNumbers
            | K::FlatTwoLine => Locked,
            K::Spellcheck | K::CorrectionPopup | K::FileTooltips => Soft,
            K::SidebarFilter | K::FollowActiveFile => Free,
        },
    }
}

/// Whether the profile owns this row outright.
#[must_use]
pub fn key_is_locked(profile: ShellProfile, key: ShellKey) -> bool {
    key_policy(profile, key) == KeyPolicy::Locked
}

/// Whether the profile only supplies a default for this row.
#[must_use]
pub fn key_is_soft(profile: ShellProfile, key: ShellKey) -> bool {
    key_policy(profile, key) == KeyPolicy::Soft
}

/// What a rejected shell operation reports.
///
/// Typed rather than a string: the UI maps each variant to a short notice and the raw detail goes to
/// the diagnostics log, which is what keeps a serde message or an absolute path out of a toast.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ShellError {
    /// The profile owns the row and the reader tried to change it.
    LockedBy {
        profile: ShellProfile,
        key: ShellKey,
    },
    /// The managed Temporary-files workspace has no profile semantics.
    UnsupportedWorkspace,
    /// Settings is bound to a workspace that is no longer the active one.
    StaleSettingsTarget,
    /// Vault metadata could not be read.
    MetadataRead(String),
    /// Vault metadata could not be written.
    MetadataWrite(String),
    /// Application settings could not be written.
    SettingsWrite(String),
    /// The persisted profile id was not a string.
    InvalidProfileType,
}

impl std::fmt::Display for ShellError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::LockedBy { profile, key } => write!(
                formatter,
                "{} is fixed by the {} profile; choose Standard to change it",
                key.label(),
                profile.label()
            ),
            Self::UnsupportedWorkspace => {
                write!(
                    formatter,
                    "profiles are not available in Temporary files mode"
                )
            }
            Self::StaleSettingsTarget => {
                write!(
                    formatter,
                    "this settings window is no longer bound to a vault"
                )
            }
            Self::MetadataRead(detail) => {
                write!(formatter, "vault metadata could not be read: {detail}")
            }
            Self::MetadataWrite(detail) => {
                write!(formatter, "vault metadata could not be written: {detail}")
            }
            Self::SettingsWrite(detail) => {
                write!(formatter, "settings could not be written: {detail}")
            }
            Self::InvalidProfileType => write!(formatter, "the stored profile id is not a string"),
        }
    }
}

impl std::error::Error for ShellError {}
