/// Complete 1:1 GlassClient theme registry matching Theme.java (8 themes, Alpine default).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ThemePalette {
    pub name: &'static str,
    pub accent: u32,
    pub accent_light: u32,
    pub panel_top: u32,
    pub panel_bottom: u32,
    pub card_inactive: u32,
    pub card_active_top: u32,
    pub card_active_bottom: u32,
    pub text_primary: u32,
    pub text_muted: u32,
}

pub const THEMES: &[ThemePalette] = &[
    ThemePalette { name: "Alpine", accent: 0xFF27_2662, accent_light: 0xFF6B_67C4, panel_top: 0xF016_1830, panel_bottom: 0xF00E_0F1F, card_inactive: 0xC21A_1B31, card_active_top: 0xF027_2662, card_active_bottom: 0xEA19_1848, text_primary: 0xFFEA_ECFF, text_muted: 0xFF93_99BE },
    ThemePalette { name: "Indigo", accent: 0xFF4F_46E5, accent_light: 0xFF9E_9BFF, panel_top: 0xF016_1830, panel_bottom: 0xF00E_0F1F, card_inactive: 0xC21A_1B31, card_active_top: 0xF04F_46E5, card_active_bottom: 0xEA2D_268A, text_primary: 0xFFFF_FFFF, text_muted: 0xFFA2_A7CC },
    ThemePalette { name: "Cyan",   accent: 0xFF38_BDF8, accent_light: 0xFF7D_D3FC, panel_top: 0xF010_1B24, panel_bottom: 0xF00B_1117, card_inactive: 0xC213_212B, card_active_top: 0xF00E_7490, card_active_bottom: 0xEA0B_4456, text_primary: 0xFFEC_FEFF, text_muted: 0xFF92_B4C6 },
    ThemePalette { name: "Purple", accent: 0xFF8B_5CF6, accent_light: 0xFFB7_94FF, panel_top: 0xF01A_132B, panel_bottom: 0xF00F_0B1B, card_inactive: 0xC21E_1632, card_active_top: 0xF06D_28D9, card_active_bottom: 0xEA3B_1578, text_primary: 0xFFF5_F3FF, text_muted: 0xFFA7_9BC4 },
    ThemePalette { name: "Blue",   accent: 0xFF3B_6CFF, accent_light: 0xFF8F_B0FF, panel_top: 0xF012_1829, panel_bottom: 0xF00B_0F1A, card_inactive: 0xC216_1D32, card_active_top: 0xF025_4EC4, card_active_bottom: 0xEA17_2F78, text_primary: 0xFFEE_F4FF, text_muted: 0xFF93_A5C8 },
    ThemePalette { name: "Pink",   accent: 0xFFEC_4899, accent_light: 0xFFF9_A8D4, panel_top: 0xF021_121E, panel_bottom: 0xF015_0B14, card_inactive: 0xC228_1624, card_active_top: 0xF0BE_185D, card_active_bottom: 0xEA70_103B, text_primary: 0xFFFD_F2F8, text_muted: 0xFFC9_9AB4 },
    ThemePalette { name: "Green",  accent: 0xFF22_C55E, accent_light: 0xFF86_EFAC, panel_top: 0xF011_1E18, panel_bottom: 0xF00B_1410, card_inactive: 0xC215_251E, card_active_top: 0xF015_803D, card_active_bottom: 0xEA0E_4E27, text_primary: 0xFFF0_FDF4, text_muted: 0xFF8E_BC9F },
    ThemePalette { name: "Red",    accent: 0xFFEF_4444, accent_light: 0xFFFC_A5A5, panel_top: 0xF022_1213, panel_bottom: 0xF016_0B0C, card_inactive: 0xC229_1617, card_active_top: 0xF0B9_1C1C, card_active_bottom: 0xEA6F_1212, text_primary: 0xFFFE_F2F2, text_muted: 0xFFC9_9696 },
];

pub fn active_theme(index: usize) -> ThemePalette {
    THEMES.get(index).copied().unwrap_or(THEMES[0])
}
