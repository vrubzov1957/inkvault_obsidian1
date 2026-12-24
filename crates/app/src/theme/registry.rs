use inkvault_core::session::{ThemeModePreference, ThemeSelection};
use std::{collections::HashMap, sync::Arc};

use super::model::{
    DEFAULT_DARK_THEME, DEFAULT_LIGHT_THEME, ResolvedTheme, ThemeAppearance, ThemeColors,
    ThemeMeta, ThemeSource,
};

pub struct ThemeRegistry {
    themes: HashMap<String, Arc<ResolvedTheme>>,
}

impl ThemeRegistry {
    #[must_use]
    pub fn with_fallbacks() -> Self {
        let mut this = Self {
            themes: HashMap::new(),
        };
        this.insert_fallback(ResolvedTheme {
            name: DEFAULT_DARK_THEME.to_owned(),
            family: "InkVault Classic".to_owned(),
            author: Some("InkVault".to_owned()),
            appearance: ThemeAppearance::Dark,
            colors: ThemeColors::classic_dark(),
            source: ThemeSource::Fallback,
        });
        this.insert_fallback(ResolvedTheme {
            name: DEFAULT_LIGHT_THEME.to_owned(),
            family: "InkVault Classic".to_owned(),
            author: Some("InkVault".to_owned()),
            appearance: ThemeAppearance::Light,
            colors: ThemeColors::light(),
            source: ThemeSource::Fallback,
        });
        this
    }

    fn insert_fallback(&mut self, theme: ResolvedTheme) {
        self.themes.insert(theme.name.clone(), Arc::new(theme));
    }

    pub fn register(&mut self, theme: ResolvedTheme) -> Result<(), String> {
        if theme.name.trim().is_empty() {
            return Err("theme name cannot be empty".to_owned());
        }
        if let Some(existing) = self.themes.get(&theme.name) {
            if existing.source == ThemeSource::Fallback && theme.source == ThemeSource::BuiltIn {
                self.themes.insert(theme.name.clone(), Arc::new(theme));
                return Ok(());
            }
            return Err(format!("duplicate theme name {:?}", theme.name));
        }
        self.themes.insert(theme.name.clone(), Arc::new(theme));
        Ok(())
    }

    #[must_use]
    pub fn get(&self, name: &str) -> Option<Arc<ResolvedTheme>> {
        self.themes.get(name).cloned()
    }

    #[must_use]
    pub fn list(&self) -> Vec<ThemeMeta> {
        let mut themes = self
            .themes
            .values()
            .map(|theme| ThemeMeta::from(theme.as_ref()))
            .collect::<Vec<_>>();
        // Iteration 128 follow-up: Horizon is the default family, so its variants lead both the
        // light and the dark rail; the rest of each appearance follows by name.
        themes.sort_by(|left, right| {
            left.appearance
                .sort_key()
                .cmp(&right.appearance.sort_key())
                .then_with(|| {
                    u8::from(left.family != "Horizon").cmp(&u8::from(right.family != "Horizon"))
                })
                .then_with(|| left.name.to_lowercase().cmp(&right.name.to_lowercase()))
        });
        themes
    }

    #[must_use]
    pub fn resolve_selection(
        &self,
        selection: &ThemeSelection,
        system_appearance: ThemeAppearance,
    ) -> Arc<ResolvedTheme> {
        let appearance = match selection.mode {
            ThemeModePreference::System => system_appearance,
            ThemeModePreference::Light => ThemeAppearance::Light,
            ThemeModePreference::Dark => ThemeAppearance::Dark,
        };
        let selected_name = match appearance {
            ThemeAppearance::Light => selection.light.as_str(),
            ThemeAppearance::Dark => selection.dark.as_str(),
        };
        if let Some(theme) = self.get(selected_name)
            && theme.appearance == appearance
        {
            return theme;
        }
        let fallback = match appearance {
            ThemeAppearance::Light => DEFAULT_LIGHT_THEME,
            ThemeAppearance::Dark => DEFAULT_DARK_THEME,
        };
        self.get(fallback).unwrap_or_else(|| {
            Arc::new(ResolvedTheme {
                name: fallback.to_owned(),
                family: "InkVault emergency fallback".to_owned(),
                author: Some("InkVault".to_owned()),
                appearance,
                colors: match appearance {
                    ThemeAppearance::Light => ThemeColors::light(),
                    ThemeAppearance::Dark => ThemeColors::classic_dark(),
                },
                source: ThemeSource::Fallback,
            })
        })
    }
}

impl ThemeAppearance {
    const fn sort_key(self) -> u8 {
        match self {
            Self::Light => 0,
            Self::Dark => 1,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::ThemeRegistry;
    use crate::theme::model::{ResolvedTheme, ThemeAppearance, ThemeColors, ThemeSource};
    use inkvault_core::session::{ThemeModePreference, ThemeSelection};

    #[test]
    fn missing_selection_falls_back_to_matching_appearance() {
        let registry = ThemeRegistry::with_fallbacks();
        let selection = ThemeSelection {
            mode: ThemeModePreference::Dark,
            light: "missing-light".into(),
            dark: "missing-dark".into(),
        };
        assert_eq!(
            registry
                .resolve_selection(&selection, ThemeAppearance::Light)
                .name,
            "InkVault Classic Dark"
        );
    }

    #[test]
    fn selection_cannot_cross_appearance_boundaries() {
        let registry = ThemeRegistry::with_fallbacks();
        let selection = ThemeSelection {
            mode: ThemeModePreference::Light,
            light: "InkVault Classic Dark".into(),
            dark: "InkVault Classic Dark".into(),
        };
        assert_eq!(
            registry
                .resolve_selection(&selection, ThemeAppearance::Dark)
                .name,
            "InkVault Light"
        );
    }

    #[test]
    fn duplicate_user_theme_is_rejected() {
        let mut registry = ThemeRegistry::with_fallbacks();
        let user = ResolvedTheme {
            name: "InkVault Classic Dark".into(),
            family: "duplicate".into(),
            author: None,
            appearance: ThemeAppearance::Dark,
            colors: ThemeColors::classic_dark(),
            source: ThemeSource::User("duplicate.json".into()),
        };
        assert!(registry.register(user).is_err());
    }
}
