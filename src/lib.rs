pub mod modules;
pub mod profiles;
pub mod theme;

use modules::{Category, ModuleState};
use profiles::Profile;
use theme::{active_theme, ThemePalette};

/// Root runtime state for GlassClient on Horizon 26.3 (.hmod).
/// Contains every real module from GlassClient 1.21.1, Alpine themes, and profiles.
pub struct GlassClientState {
    pub theme_index: usize,
    pub modules: Vec<ModuleState>,
    pub active_profile: Profile,
    pub nickname: String,
    pub show_watermark: bool,
}

impl Default for GlassClientState {
    fn default() -> Self {
        Self {
            theme_index: 0, // Alpine midnight-indigo
            modules: modules::default_modules(),
            active_profile: Profile::Default,
            nickname: String::from("Player"),
            show_watermark: true,
        }
    }
}

impl GlassClientState {
    pub fn palette(&self) -> ThemePalette {
        active_theme(self.theme_index)
    }

    pub fn is_enabled(&self, id: &str) -> bool {
        self.modules.iter().any(|m| m.id == id && m.enabled)
    }

    pub fn toggle_module(&mut self, id: &str) -> Option<bool> {
        modules::toggle(&mut self.modules, id)
    }

    pub fn apply_profile(&mut self, profile: Profile) {
        self.active_profile = profile;
        profile.apply(&mut self.modules);
    }

    pub fn modules_in(&self, category: Option<Category>) -> Vec<&ModuleState> {
        self.modules
            .iter()
            .filter(|m| category.map_or(true, |c| m.category == c))
            .collect()
    }

    pub fn enabled_count(&self) -> usize {
        self.modules.iter().filter(|m| m.enabled).count()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn alpine_default_theme_and_full_modules() {
        let mut state = GlassClientState::default();
        assert_eq!(state.palette().name, "Alpine");
        assert!(state.modules.len() >= 50, "Expected full GlassClient module list");
        let was_on = state.is_enabled("hud_fps");
        assert_eq!(state.toggle_module("hud_fps"), Some(!was_on));
        state.apply_profile(Profile::Pvp);
        assert!(state.is_enabled("toggle_sprint"));
        assert!(state.is_enabled("hud_cps"));
    }
}
