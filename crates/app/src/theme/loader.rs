use inkvault_core::session::config_dir;
use std::{
    fs,
    path::{Path, PathBuf},
};

use super::{
    model::{ResolvedTheme, ThemeAppearance, ThemeColors, ThemeFamilySpec, ThemeSource},
    registry::ThemeRegistry,
};

const MAX_THEME_FILE_BYTES: u64 = 1024 * 1024;
const THEME_SCHEMA: &str = "inkvault://schemas/themes/v1";

pub struct ThemeLoadBundle {
    pub registry: ThemeRegistry,
    pub diagnostics: Vec<String>,
}

pub fn load_registry() -> ThemeLoadBundle {
    let ThemeLoadBundle {
        mut registry,
        mut diagnostics,
    } = load_builtin_registry();

    if let Some(theme_dir) = theme_dir() {
        match fs::read_dir(&theme_dir) {
            Ok(entries) => {
                let mut paths = entries
                    .filter_map(Result::ok)
                    .map(|entry| entry.path())
                    .filter(|path| {
                        path.extension()
                            .and_then(|extension| extension.to_str())
                            .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
                    })
                    .collect::<Vec<_>>();
                paths.sort();
                for path in paths {
                    match read_theme_file(&path) {
                        Ok(bytes) => load_family_bytes(
                            &bytes,
                            ThemeSource::User(path.clone()),
                            &path.display().to_string(),
                            &mut registry,
                            &mut diagnostics,
                        ),
                        Err(error) => diagnostics.push(format!("{}: {error}", path.display())),
                    }
                }
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(error) => diagnostics.push(format!(
                "could not read theme directory {}: {error}",
                theme_dir.display()
            )),
        }
    }

    for diagnostic in &diagnostics {
        tracing::warn!(message = %diagnostic, "theme load diagnostic");
    }
    ThemeLoadBundle {
        registry,
        diagnostics,
    }
}

fn load_builtin_registry() -> ThemeLoadBundle {
    let mut registry = ThemeRegistry::with_fallbacks();
    let mut diagnostics = Vec::new();
    load_family_bytes(
        include_bytes!("../../assets/themes/inkvault-classic.json"),
        ThemeSource::BuiltIn,
        "built-in:inkvault-classic.json",
        &mut registry,
        &mut diagnostics,
    );
    load_family_bytes(
        include_bytes!("../../assets/themes/inkvault-aurora.json"),
        ThemeSource::BuiltIn,
        "built-in:inkvault-aurora.json",
        &mut registry,
        &mut diagnostics,
    );
    // Iteration 79, item 11. Each family is one file so a reader who dislikes a palette can delete
    // nothing and ignore it, and so the next palette is one `include_bytes!` rather than an edit to
    // a growing table. The order here is the order the Settings list shows them in.
    load_family_bytes(
        include_bytes!("../../assets/themes/inkvault-horizon.json"),
        ThemeSource::BuiltIn,
        "built-in:inkvault-horizon.json",
        &mut registry,
        &mut diagnostics,
    );
    load_family_bytes(
        include_bytes!("../../assets/themes/inkvault-simplenote.json"),
        ThemeSource::BuiltIn,
        "built-in:inkvault-simplenote.json",
        &mut registry,
        &mut diagnostics,
    );
    load_family_bytes(
        include_bytes!("../../assets/themes/inkvault-catppuccin.json"),
        ThemeSource::BuiltIn,
        "built-in:inkvault-catppuccin.json",
        &mut registry,
        &mut diagnostics,
    );
    load_family_bytes(
        include_bytes!("../../assets/themes/inkvault-rose-pine.json"),
        ThemeSource::BuiltIn,
        "built-in:inkvault-rose-pine.json",
        &mut registry,
        &mut diagnostics,
    );
    // Iteration 128, item 8: the 41 Rex themes plus the 3 legacy Nexus themes imported from the
    // terminal theme collection. The Horizon pair is prefixed `Nexus` so it does not collide with
    // the InkVault Horizon family above.
    load_family_bytes(
        include_bytes!("../../assets/themes/inkvault-rex.json"),
        ThemeSource::BuiltIn,
        "built-in:inkvault-rex.json",
        &mut registry,
        &mut diagnostics,
    );
    load_family_bytes(
        include_bytes!("../../assets/themes/inkvault-nexus.json"),
        ThemeSource::BuiltIn,
        "built-in:inkvault-nexus.json",
        &mut registry,
        &mut diagnostics,
    );
    ThemeLoadBundle {
        registry,
        diagnostics,
    }
}

pub fn install_theme_file(source: &Path) -> Result<(PathBuf, ThemeLoadBundle), String> {
    if !source.is_file() {
        return Err("selected theme path is not a regular file".to_owned());
    }
    if !source
        .extension()
        .and_then(|extension| extension.to_str())
        .is_some_and(|extension| extension.eq_ignore_ascii_case("json"))
    {
        return Err("theme file must use the .json extension".to_owned());
    }
    let bytes = read_theme_file(source)?;
    validate_family_bytes(&bytes, &source.display().to_string())?;

    let directory =
        theme_dir().ok_or_else(|| "application config directory is unavailable".to_owned())?;
    fs::create_dir_all(&directory)
        .map_err(|error| format!("could not create {}: {error}", directory.display()))?;
    let file_name = source
        .file_name()
        .and_then(|name| name.to_str())
        .ok_or_else(|| "theme file name is not valid UTF-8".to_owned())?;
    let mut destination = directory.join(file_name);
    if destination.exists() {
        let stem = source
            .file_stem()
            .and_then(|stem| stem.to_str())
            .unwrap_or("theme");
        for suffix in 2..=9999 {
            let candidate = directory.join(format!("{stem}-{suffix}.json"));
            if !candidate.exists() {
                destination = candidate;
                break;
            }
        }
        if destination.exists() {
            return Err("could not choose a free destination theme file name".to_owned());
        }
    }
    fs::write(&destination, &bytes)
        .map_err(|error| format!("could not install {}: {error}", destination.display()))?;
    Ok((destination, load_registry()))
}

#[must_use]
pub fn theme_dir() -> Option<PathBuf> {
    config_dir().map(|path| path.join("themes"))
}

fn read_theme_file(path: &Path) -> Result<Vec<u8>, String> {
    let metadata =
        fs::metadata(path).map_err(|error| format!("could not inspect theme file: {error}"))?;
    if metadata.len() > MAX_THEME_FILE_BYTES {
        return Err(format!(
            "theme file exceeds the {} KiB size limit",
            MAX_THEME_FILE_BYTES / 1024
        ));
    }
    fs::read(path).map_err(|error| format!("could not read theme file: {error}"))
}

fn validate_family_bytes(bytes: &[u8], source_label: &str) -> Result<(), String> {
    let family: ThemeFamilySpec = serde_json::from_slice(bytes)
        .map_err(|error| format!("{source_label}: invalid theme JSON: {error}"))?;
    validate_family_header(&family, source_label)?;
    if family.themes.is_empty() {
        return Err(format!("{source_label}: theme family contains no variants"));
    }
    for spec in &family.themes {
        if spec.name.trim().is_empty() {
            return Err(format!("{source_label}: theme variant has an empty name"));
        }
        let mut colors = match spec.appearance {
            ThemeAppearance::Light => ThemeColors::light(),
            ThemeAppearance::Dark => ThemeColors::classic_dark(),
        };
        colors.apply_refinement(&spec.style, &spec.name, &mut Vec::new())?;
    }
    Ok(())
}

fn load_family_bytes(
    bytes: &[u8],
    source: ThemeSource,
    source_label: &str,
    registry: &mut ThemeRegistry,
    diagnostics: &mut Vec<String>,
) {
    let family: ThemeFamilySpec = match serde_json::from_slice(bytes) {
        Ok(family) => family,
        Err(error) => {
            diagnostics.push(format!("{source_label}: invalid theme JSON: {error}"));
            return;
        }
    };
    if let Err(error) = validate_family_header(&family, source_label) {
        diagnostics.push(error);
        return;
    }
    if family.themes.is_empty() {
        diagnostics.push(format!("{source_label}: theme family contains no variants"));
        return;
    }

    for spec in family.themes {
        if spec.name.trim().is_empty() {
            diagnostics.push(format!("{source_label}: theme variant has an empty name"));
            continue;
        }
        let mut colors = match spec.appearance {
            ThemeAppearance::Light => ThemeColors::light(),
            ThemeAppearance::Dark => ThemeColors::classic_dark(),
        };
        if let Err(error) = colors.apply_refinement(&spec.style, &spec.name, diagnostics) {
            diagnostics.push(format!("{source_label}: {error}"));
            continue;
        }
        diagnostics.extend(
            colors
                .contrast_warnings(&spec.name)
                .into_iter()
                .map(|warning| format!("{source_label}: {warning}")),
        );
        let theme = ResolvedTheme {
            name: spec.name,
            family: family.name.clone(),
            author: family.author.clone(),
            appearance: spec.appearance,
            colors,
            source: source.clone(),
        };
        if let Err(error) = registry.register(theme) {
            diagnostics.push(format!("{source_label}: {error}"));
        }
    }
}

fn validate_family_header(family: &ThemeFamilySpec, source_label: &str) -> Result<(), String> {
    if family.schema_version != 1 {
        return Err(format!(
            "{source_label}: unsupported theme schema version {}",
            family.schema_version
        ));
    }
    if let Some(schema) = &family.schema
        && schema != THEME_SCHEMA
    {
        return Err(format!(
            "{source_label}: unsupported theme schema URI {schema:?}"
        ));
    }
    if family.name.trim().is_empty() {
        return Err(format!("{source_label}: theme family name cannot be empty"));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::{load_builtin_registry, validate_family_bytes};
    use crate::theme::ThemeAppearance;
    use crate::theme::model::{ThemeColors, ThemeFamilySpec};

    #[test]
    fn built_in_theme_families_are_always_available() {
        let bundle = load_builtin_registry();
        for name in [
            "InkVault Classic Dark",
            "InkVault Light",
            "Aurora Night",
            "Aurora Day",
            // Iteration 79, item 11: the reference palette the request named, a monochrome family,
            // and two modern palettes that are commonly asked for.
            "Horizon Dark",
            "Simplenote Light",
            "Simplenote Dark",
            "Catppuccin Mocha",
            "Catppuccin Latte",
            "Rosé Pine Moon",
            "Rosé Pine Dawn",
            // Iteration 128, item 8: the imported Rex family and the legacy Nexus variants.
            "Merino Dark",
            "Merino Light",
            "Alpine Milk",
            "Abyssal Trench",
            "Nexus Eva Dim (Legacy)",
            "Nexus Horizon",
            "Nexus Horizon Bright",
        ] {
            assert!(bundle.registry.get(name).is_some(), "missing {name}");
        }
        assert!(
            bundle.diagnostics.is_empty(),
            "built-in theme diagnostics: {:?}",
            bundle.diagnostics
        );
    }

    /// Iteration 128, item 8: all 44 imported Nexus/Rex variants are registered (41 Rex plus the
    /// 3 legacy Nexus themes) and load without diagnostics.
    #[test]
    fn imported_rex_and_legacy_nexus_themes_are_all_available() {
        let bundle = load_builtin_registry();
        let list = bundle.registry.list();
        let rex = list.iter().filter(|meta| meta.family == "Rex").count();
        let nexus = list.iter().filter(|meta| meta.family == "Nexus").count();
        assert_eq!(rex, 41, "Rex variants");
        assert_eq!(nexus, 3, "legacy Nexus variants");
        assert!(
            bundle.diagnostics.is_empty(),
            "built-in theme diagnostics: {:?}",
            bundle.diagnostics
        );
    }

    /// Iteration 128 follow-up: Horizon is the default family, so it is the first card in both
    /// appearance rails and every other theme follows.
    #[test]
    fn horizon_themes_are_first_in_both_appearance_rails() {
        let bundle = load_builtin_registry();
        let list = bundle.registry.list();
        let first_light = list
            .iter()
            .find(|meta| meta.appearance == ThemeAppearance::Light)
            .expect("a light theme");
        let first_dark = list
            .iter()
            .find(|meta| meta.appearance == ThemeAppearance::Dark)
            .expect("a dark theme");
        assert_eq!(first_light.name, "Horizon Bright");
        assert_eq!(first_dark.name, "Horizon Dark");
    }

    /// Every built-in variant has to be *usable*, not merely present: the three pairs
    /// `contrast_warnings` measures are the ones a reader would otherwise fail to read. This is the
    /// same check the loader already runs into `diagnostics`; stating it per variant means a palette
    /// that fails names itself instead of only appearing in the aggregate.
    #[test]
    fn every_built_in_variant_meets_the_contrast_floor() {
        let bundle = load_builtin_registry();
        for meta in bundle.registry.list() {
            let theme = bundle
                .registry
                .get(&meta.name)
                .expect("listed theme resolves");
            let warnings = theme.colors.contrast_warnings(&meta.name);
            assert!(warnings.is_empty(), "{}: {warnings:?}", meta.name);
        }
    }

    /// The spoken-row band is a *wash*, and every built-in family chooses it.
    ///
    /// Two properties a palette can get wrong without failing anything else: an opaque band erases
    /// the text it covers, and a band equal to the selection colour makes "being spoken" and
    /// "selected" the same statement. The hue is deliberately not asserted — a family may tint its
    /// band however it likes — but it must not be fully transparent either, which would be a token
    /// that paints nothing.
    #[test]
    fn every_built_in_variant_has_a_translucent_spoken_row_wash() {
        let bundle = load_builtin_registry();
        for meta in bundle.registry.list() {
            let colors = bundle
                .registry
                .get(&meta.name)
                .expect("listed theme resolves")
                .colors;
            let band = colors.read_aloud_line_background;
            assert!(band.a > 0.0, "{}: the band is fully transparent", meta.name);
            assert!(
                band.a < 1.0,
                "{}: the band is opaque and erases the row it marks",
                meta.name
            );
            assert_ne!(
                band, colors.editor_selection_background,
                "{}: the band is the selection colour",
                meta.name
            );
        }
    }

    /// Red stays red and blue stays blue, in every family.
    ///
    /// The monochrome Simplenote family greyed out `error` and `info` when it was added, which took
    /// away the red spelling wave and the blue informational tone. Those two roles are read as
    /// *meaning* rather than as decoration, so a palette may choose any red and any blue but may not
    /// choose a grey (iteration 80, item 2). The assertion is on the channel order rather than on a
    /// hex value, which is what lets each family keep its own hue.
    #[test]
    fn diagnostic_roles_stay_red_and_blue_in_every_family() {
        let bundle = load_builtin_registry();
        for meta in bundle.registry.list() {
            let colors = bundle
                .registry
                .get(&meta.name)
                .expect("listed theme resolves")
                .colors;
            let error = colors.error;
            assert!(
                error.r > error.g && error.r > error.b,
                "{}: error is not red",
                meta.name
            );
            let info = colors.info;
            assert!(info.b > info.r, "{}: info is not blue", meta.name);
        }
    }

    /// The active find match is a colour the theme states, not a constant the painter falls back to.
    ///
    /// The role existed since ADR-0050, but no JSON token reached it: `apply_refinement` had no
    /// mapping for it, so every variant showed the built-in yellow while the plain match wore the
    /// theme's own fill -- the active match was the one thing in the editor the theme could not
    /// reach (iteration 80 correction). The proof that a variant *states* the token has to read the
    /// refinement spec, not the resolved palette: a default that happens to differ would pass a
    /// palette-only check.
    #[test]
    fn every_built_in_variant_states_an_active_search_match() {
        let families = [
            (
                "aurora",
                include_bytes!("../../assets/themes/inkvault-aurora.json").as_slice(),
            ),
            (
                "catppuccin",
                include_bytes!("../../assets/themes/inkvault-catppuccin.json").as_slice(),
            ),
            (
                "classic",
                include_bytes!("../../assets/themes/inkvault-classic.json").as_slice(),
            ),
            (
                "horizon",
                include_bytes!("../../assets/themes/inkvault-horizon.json").as_slice(),
            ),
            (
                "rose-pine",
                include_bytes!("../../assets/themes/inkvault-rose-pine.json").as_slice(),
            ),
            (
                "simplenote",
                include_bytes!("../../assets/themes/inkvault-simplenote.json").as_slice(),
            ),
        ];
        for (label, bytes) in families {
            let family: ThemeFamilySpec = serde_json::from_slice(bytes)
                .unwrap_or_else(|error| panic!("{label}: invalid theme JSON: {error}"));
            for theme in &family.themes {
                assert!(
                    theme.style.active_search_match_background.is_some(),
                    "{} ({label}): the variant does not state search.active_match_background",
                    theme.name
                );
            }
        }
    }

    /// And what it states is its own colour: the plain fill says "this text matches", the active one
    /// says "and this is the one you are on" (ADR-0050 §7) -- a theme that collapses the two brings
    /// back the ambiguity the roles were split to remove, and one that reuses the selection or the
    /// spoken band makes the find bar lie about which surface it is.
    #[test]
    fn the_active_search_match_is_its_own_colour_in_every_variant() {
        let bundle = load_builtin_registry();
        for meta in bundle.registry.list() {
            let colors = bundle
                .registry
                .get(&meta.name)
                .expect("listed theme resolves")
                .colors;
            let active = colors.active_search_match_background;
            assert_ne!(
                active, colors.search_match_background,
                "{}: the active match is the plain match colour",
                meta.name
            );
            assert_ne!(
                active, colors.editor_selection_background,
                "{}: the active match is the selection colour",
                meta.name
            );
            assert_ne!(
                active, colors.read_aloud_line_background,
                "{}: the active match is the spoken band colour",
                meta.name
            );
        }
    }

    /// The correction underline is a colour the themes state, and it is never the link's.
    ///
    /// The mark says "this word was changed a moment ago, undo puts it back" (iteration 81, item
    /// 11). It borrowed `link` until then, which is right only where a palette's link is a cool
    /// blue: Horizon's is `#E95378`, so every corrected word in that theme read as a rejected one.
    /// The proof that a variant *states* the token reads the refinement spec rather than the
    /// resolved palette — a default that merely differs would pass a palette-only check — and the
    /// inequality is the part that keeps the borrowed meaning from coming back one family at a time.
    #[test]
    fn every_built_in_variant_states_its_own_correction_underline() {
        let families = [
            (
                "aurora",
                include_bytes!("../../assets/themes/inkvault-aurora.json").as_slice(),
            ),
            (
                "catppuccin",
                include_bytes!("../../assets/themes/inkvault-catppuccin.json").as_slice(),
            ),
            (
                "classic",
                include_bytes!("../../assets/themes/inkvault-classic.json").as_slice(),
            ),
            (
                "horizon",
                include_bytes!("../../assets/themes/inkvault-horizon.json").as_slice(),
            ),
            (
                "rose-pine",
                include_bytes!("../../assets/themes/inkvault-rose-pine.json").as_slice(),
            ),
            (
                "simplenote",
                include_bytes!("../../assets/themes/inkvault-simplenote.json").as_slice(),
            ),
        ];
        for (label, bytes) in families {
            let family: ThemeFamilySpec = serde_json::from_slice(bytes)
                .unwrap_or_else(|error| panic!("{label}: invalid theme JSON: {error}"));
            for theme in &family.themes {
                assert!(
                    theme.style.spelling_correction_underline.is_some(),
                    "{} ({label}): the variant does not state spelling.correction_underline",
                    theme.name
                );
            }
        }
        let bundle = load_builtin_registry();
        for meta in bundle.registry.list() {
            let colors = bundle
                .registry
                .get(&meta.name)
                .expect("listed theme resolves")
                .colors;
            let underline = colors.spelling_correction_underline;
            assert_ne!(
                underline, colors.link,
                "{}: the correction underline borrows the link colour",
                meta.name
            );
            assert_ne!(
                underline, colors.error,
                "{}: the correction underline is the error colour",
                meta.name
            );
            assert_eq!(
                underline.a, 1.0,
                "{}: the correction underline is translucent, so it fades into the ground",
                meta.name
            );
        }
    }

    /// Horizon ships both appearances (iteration 81, item 11).
    ///
    /// The family was dark-only while `horizon-light.json` sat in the repository root, so a reader
    /// on the light appearance had no Horizon to choose. Both variants are named here rather than
    /// counted, because the report asked for *that* light variant, not for "one more light theme".
    #[test]
    fn the_horizon_family_ships_both_appearances() {
        let bundle = load_builtin_registry();
        let horizon = bundle
            .registry
            .list()
            .into_iter()
            .filter(|meta| meta.family == "Horizon")
            .map(|meta| (meta.name, meta.appearance))
            .collect::<Vec<_>>();
        assert!(
            horizon.contains(&("Horizon Dark".to_owned(), ThemeAppearance::Dark)),
            "{horizon:?}"
        );
        assert!(
            horizon.contains(&("Horizon Bright".to_owned(), ThemeAppearance::Light)),
            "{horizon:?}"
        );
    }

    /// Horizon Bright's *surfaces* are neutral; its colour lives in the marks (iteration 95, item 3).
    ///
    /// The reader's complaint was that the light theme looked "slightly orange in all sorts of
    /// places". The palette it was built from (`tmp/horizon-light.json`) is a warm one: cream
    /// backgrounds, peach hovers, a brownish muted grey. Those roles are *surfaces* — they are the
    /// ground a label sits on, so a cast in them reads as a cast on every label in the window, which
    /// is exactly the "orange headings everywhere" the reader described. The Horizon identity is
    /// supposed to live in `accent` and in the heading/strong/emphasis colours, so the rule this test
    /// pins is one-sided: **no surface may be warmer than neutral** (red must not exceed blue), while
    /// the accent and the headings keep their hue.
    ///
    /// It is deliberately not an equality list: a future palette may pick a different neutral, and a
    /// test that named ten hex strings would have to be edited for a one-shade change while catching
    /// nothing. Warmth is the property the reader asked about.
    #[test]
    fn horizon_bright_surfaces_carry_no_warm_cast() {
        let document: serde_json::Value =
            serde_json::from_slice(include_bytes!("../../assets/themes/inkvault-horizon.json"))
                .expect("horizon theme JSON parses");
        let bright = document["themes"]
            .as_array()
            .expect("themes array")
            .iter()
            .find(|theme| theme["name"] == "Horizon Bright")
            .expect("Horizon Bright variant");
        let style = &bright["style"];
        // The ground under text, the chrome around it, and the muted text itself. Selection, search
        // matches and the read-aloud band are absent on purpose: they are marks, and the accent is
        // allowed to tint them.
        for role in [
            "background",
            "surface.background",
            "sidebar.background",
            "tab_bar.background",
            "tab.active_background",
            "tab.inactive_background",
            "element.hover",
            "element.selected",
            "border",
            "text.muted",
            "icon.muted",
            "editor.background",
            "editor.code_block.background",
            "minimap.code_block.background",
            "scrollbar.thumb",
        ] {
            let hex = style[role]
                .as_str()
                .unwrap_or_else(|| panic!("{role} is not a colour"));
            let channels = |offset: usize| {
                u8::from_str_radix(&hex[offset..offset + 2], 16)
                    .unwrap_or_else(|_| panic!("{role}: {hex} is not a hex colour"))
            };
            let (red, blue) = (channels(1), channels(5));
            assert!(
                red <= blue,
                "{role} is {hex}: a surface must not be warmer than neutral, or every label on it \
                 reads orange (iteration 95, item 3)"
            );
        }
        // The identity is kept where the reader asked for it.
        assert_eq!(style["accent"].as_str(), Some("#E84A72FF"));
        assert_eq!(
            style["syntax"]["markdown.heading"]["color"].as_str(),
            Some("#DA103FFF")
        );
    }

    #[test]
    fn portable_classic_dark_matches_emergency_fallback_palette() {
        let family: ThemeFamilySpec =
            serde_json::from_slice(include_bytes!("../../assets/themes/inkvault-classic.json"))
                .expect("classic theme JSON parses");
        let spec = family
            .themes
            .iter()
            .find(|theme| theme.name == "InkVault Classic Dark")
            .expect("classic dark variant");
        let mut colors = ThemeColors::classic_dark();
        colors
            .apply_refinement(&spec.style, &spec.name, &mut Vec::new())
            .expect("classic theme colors");
        assert_eq!(colors, ThemeColors::classic_dark());
    }

    #[test]
    fn partial_theme_refinement_is_valid() {
        let partial = br##"{
            "$schema": "inkvault://schemas/themes/v1",
            "schema_version": 1,
            "name": "Partial",
            "themes": [{
                "name": "Partial Dark",
                "appearance": "dark",
                "style": {"accent": "#123456FF"}
            }]
        }"##;
        assert!(validate_family_bytes(partial, "fixture").is_ok());
    }

    #[test]
    fn unsupported_schema_and_invalid_color_are_rejected() {
        let future = br#"{
            "schema_version": 2,
            "name": "Future",
            "themes": [{"name":"Future","appearance":"dark","style":{}}]
        }"#;
        assert!(validate_family_bytes(future, "fixture").is_err());

        let bad = br##"{
            "$schema": "inkvault://schemas/themes/v1",
            "schema_version": 1,
            "name": "Bad",
            "themes": [{"name":"Bad","appearance":"dark","style":{"text":"red"}}]
        }"##;
        assert!(validate_family_bytes(bad, "fixture").is_err());
    }

    /// The tab strip states one contract in every bundled variant (iteration 88, item 2; the
    /// contract itself supersedes the bar-based form of ADR-0131).
    ///
    /// Three clauses, each of which has to hold for every family or the theme is not shipped:
    ///
    /// 1. **the active tab is the editor's own ground** — the note continues into its tab, which is
    ///    what makes the active tab read as *here* rather than as a raised chip;
    /// 2. **the inactive tab is darker than the active one** — it recedes into a shelf under the
    ///    strip instead of lifting off it, so the reader reads the strip as the top of the note and
    ///    the inactive tabs as the places they are not;
    /// 3. **the inactive tab is distinct from the active one** — a tab the reader cannot tell apart
    ///    from the note is a tab they cannot find. The floor is a **perceptual** one (six points of
    ///    CIE L*), because a channel-difference floor is the wrong measure on a dark ground: the
    ///    reader reported insufficient contrast on Horizon Dark, whose pair cleared the old 4/255
    ///    floor at 10/255 while still reading as two shades of black. L* is compressive in exactly
    ///    the way the eye is, so one number works for a near-black palette and for a white one, and
    ///    it is the same measure the tab stripe's fade is judged by.
    ///
    /// The strip's *own* ground is the inactive tab's (`BG_TAB_INACTIVE` in `render_tabbar`), which
    /// is why the bar colour is no longer part of this contract: `tab_bar.background` is the top
    /// command bar's role again, and Horizon Bright's chrome reading white is a fact about the bar,
    /// not the strip.
    #[test]
    fn every_built_in_variant_keeps_the_tab_ground_contract() {
        /// The smallest step that reads as an edge rather than as a shade of the same surface.
        const MIN_TAB_DELTA_LSTAR: f32 = 6.0;
        /// Rounding to 8 bits can give back a hair less than the arithmetic asked for.
        const ROUNDING_SLACK: f32 = 0.15;
        /// The channel's sRGB transfer function: L* is defined on **linear** luminance, and
        /// computing it on the gamma-encoded channels the theme states would compress the dark end
        /// and report a near-black pair as further apart than the eye sees it.
        fn linear(channel: f32) -> f32 {
            if channel <= 0.040_45 {
                channel / 12.92
            } else {
                ((channel + 0.055) / 1.055).powf(2.4)
            }
        }
        /// Rec. 709 luminance on the linearized channels. Every tab ground is opaque, so the alpha
        /// plays no part in the comparison.
        fn luminance(color: gpui::Rgba) -> f32 {
            0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
        }
        /// CIE L*, the lightness axis: 0 is black, 100 is white, and equal steps look equal.
        fn lightness(color: gpui::Rgba) -> f32 {
            let y = luminance(color);
            if y > 0.008_856 {
                116.0 * y.cbrt() - 16.0
            } else {
                903.3 * y
            }
        }
        let bundle = load_builtin_registry();
        for meta in bundle.registry.list() {
            let colors = &bundle
                .registry
                .get(&meta.name)
                .expect("listed theme resolves")
                .colors;
            let active = colors.tab_active_background;
            let inactive = colors.tab_inactive_background;
            assert_eq!(
                active, colors.editor_background,
                "{}: the active tab is not the editor's ground, so the note does not continue into it",
                meta.name
            );
            assert!(
                luminance(inactive) < luminance(active),
                "{}: the inactive tab is not darker than the active one, so it does not recede into the shelf",
                meta.name
            );
            assert!(
                lightness(active) - lightness(inactive) >= MIN_TAB_DELTA_LSTAR - ROUNDING_SLACK,
                "{}: the inactive tab cannot be told apart from the active one ({} L* apart, {} needed)",
                meta.name,
                lightness(active) - lightness(inactive),
                MIN_TAB_DELTA_LSTAR
            );
        }
    }
}
