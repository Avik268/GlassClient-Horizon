/// GlassClient profiles (1:1 presets matching GlassClient 1.21.1).
use crate::modules::{self, ModuleState};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Profile {
    Default,
    Performance,
    Pvp,
    Clean,
}

impl Profile {
    pub const ALL: &'static [Profile] = &[Self::Default, Self::Performance, Self::Pvp, Self::Clean];

    pub const fn name(self) -> &'static str {
        match self {
            Self::Default => "Default",
            Self::Performance => "FPS Boost",
            Self::Pvp => "PvP",
            Self::Clean => "Minimal",
        }
    }

    pub fn apply(self, mods: &mut [ModuleState]) {
        match self {
            Self::Default => {
                *mods = modules::default_modules();
            }
            Self::Performance => {
                for m in mods.iter_mut() {
                    m.enabled = matches!(
                        m.id,
                        "entity_culling" | "adv_block_culling" | "occlusion_culling"
                        | "smart_particles" | "fps_stabilizer" | "power_saver"
                        | "particle_limit" | "memory_cleanup" | "hud_fps" | "fullbright"
                    );
                }
            }
            Self::Pvp => {
                for m in mods.iter_mut() {
                    m.enabled = matches!(
                        m.id,
                        "toggle_sprint" | "fullbright" | "low_fire" | "low_shield"
                        | "no_hurt_cam" | "auto_gg" | "hitbox" | "hud_fps" | "hud_cps"
                        | "hud_keystrokes" | "hud_armor" | "hud_potions" | "hud_ping"
                        | "hud_reach" | "hud_combo" | "hud_target" | "hud_totems"
                        | "hud_arrows" | "hud_armorbar"
                    );
                }
            }
            Self::Clean => {
                for m in mods.iter_mut() {
                    m.enabled = matches!(m.id, "hud_fps" | "hud_coords" | "fullbright" | "toggle_sprint");
                }
            }
        }
    }
}
