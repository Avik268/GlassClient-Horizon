/// Complete 1:1 GlassClient module registry ported directly from ModuleManager.java.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Category {
    Features,
    Rendering,
    Performance,
    Hud,
}

impl Category {
    pub const fn label(self) -> &'static str {
        match self {
            Self::Features => "Features",
            Self::Rendering => "Rendering",
            Self::Performance => "Performance",
            Self::Hud => "HUD",
        }
    }
}

#[derive(Clone, Debug)]
pub struct ModuleState {
    pub id: &'static str,
    pub name: &'static str,
    pub description: &'static str,
    pub category: Category,
    pub enabled: bool,
}

pub fn default_modules() -> Vec<ModuleState> {
    vec![
        ModuleState { id: "toggle_sprint", name: "Toggle Sprint", description: "Always sprint while moving", category: Category::Features, enabled: false },
        ModuleState { id: "zoom", name: "Zoom", description: "Hold the zoom key to zoom in", category: Category::Features, enabled: true },
        ModuleState { id: "freelook", name: "Freelook", description: "Look around without turning", category: Category::Features, enabled: true },
        ModuleState { id: "fullbright", name: "Fullbright", description: "Maximum brightness everywhere", category: Category::Features, enabled: false },
        ModuleState { id: "nametag", name: "Nametag", description: "Own nametag and nametag range", category: Category::Features, enabled: false },
        ModuleState { id: "auto_reconnect", name: "Auto Reconnect", description: "Rejoin the server after a disconnect", category: Category::Features, enabled: false },
        ModuleState { id: "leave_check", name: "Leave Check", description: "Asks before you leave a game", category: Category::Features, enabled: false },
        ModuleState { id: "entity_culling", name: "Entity Culling", description: "Hide entities you can't see", category: Category::Rendering, enabled: true },
        ModuleState { id: "adv_block_culling", name: "Adv. Block Culling", description: "Hide far or enclosed chests/signs", category: Category::Rendering, enabled: false },
        ModuleState { id: "occlusion_culling", name: "Occlusion Culling", description: "Hide chests/signs behind walls", category: Category::Rendering, enabled: false },
        ModuleState { id: "block_outline", name: "Block Outline", description: "Custom colour for the block outline", category: Category::Rendering, enabled: false },
        ModuleState { id: "frame_gen", name: "Frame Gen", description: "Auto FPS boost: trims extras when FPS is low", category: Category::Performance, enabled: false },
        ModuleState { id: "dynamic_render", name: "Dynamic Render Dist", description: "Adjusts distance to hold FPS", category: Category::Performance, enabled: false },
        ModuleState { id: "smart_particles", name: "Smart Particles", description: "Fewer particles when FPS drops", category: Category::Performance, enabled: false },
        ModuleState { id: "fps_stabilizer", name: "FPS Stabilizer", description: "Caps FPS for steady frame times", category: Category::Performance, enabled: false },
        ModuleState { id: "smart_vsync", name: "Smart VSync", description: "VSync on only when it helps", category: Category::Performance, enabled: false },
        ModuleState { id: "power_saver", name: "Power Saver", description: "Lower FPS cap in menus and background", category: Category::Performance, enabled: false },
        ModuleState { id: "particle_limit", name: "Particle Limiter", description: "Caps how many particles are alive", category: Category::Performance, enabled: false },
        ModuleState { id: "memory_cleanup", name: "Memory Cleanup", description: "Frees RAM while you are in a menu", category: Category::Performance, enabled: false },
        ModuleState { id: "hud_fps", name: "FPS Counter", description: "Shows your frames per second", category: Category::Hud, enabled: true },
        ModuleState { id: "hud_cps", name: "CPS Counter", description: "Clicks per second", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_keystrokes", name: "Keystrokes HUD", description: "Shows WASD and mouse keys", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_armor", name: "Armor Status HUD", description: "Armor and durability", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_potions", name: "Potion Effects HUD", description: "Active effects and timers", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_coords", name: "Coordinates HUD", description: "Your XYZ position", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_direction", name: "Direction HUD", description: "Compass direction you face", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_ping", name: "Ping Display", description: "Server latency", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_speed", name: "Speed Display", description: "Your movement speed", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_reach", name: "Reach Display", description: "Distance of your last hit", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_combo", name: "Combo Counter", description: "Hits in a row", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_target", name: "Target HUD", description: "Health of the mob you look at", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_inventory", name: "Inventory HUD", description: "Your inventory on screen", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_clock", name: "Clock HUD", description: "Real-world time", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_memory", name: "Memory Usage HUD", description: "Game RAM usage", category: Category::Hud, enabled: false },
        ModuleState { id: "waypoints", name: "Waypoints", description: "World markers (/waypoint add|remove|list|clear)", category: Category::Features, enabled: false },
        ModuleState { id: "auto_gg", name: "AutoGG", description: "Says gg when a game ends", category: Category::Features, enabled: false },
        ModuleState { id: "snaplook", name: "Snaplook", description: "Hold a key to look behind you", category: Category::Features, enabled: false },
        ModuleState { id: "bob", name: "Bob", description: "Strength of view bobbing (100 = vanilla)", category: Category::Features, enabled: false },
        ModuleState { id: "fov_mod", name: "FOV Mod", description: "Custom field of view 1-200", category: Category::Features, enabled: false },
        ModuleState { id: "no_hurt_cam", name: "No Hurt Cam", description: "No camera shake when you take damage", category: Category::Features, enabled: false },
        ModuleState { id: "low_fire", name: "Low Fire", description: "Lowers the fire overlay", category: Category::Features, enabled: false },
        ModuleState { id: "low_shield", name: "Low Shield", description: "Lowers the shield in first person", category: Category::Features, enabled: false },
        ModuleState { id: "totem_height", name: "Totem Height", description: "Where the totem pop animation plays", category: Category::Features, enabled: false },
        ModuleState { id: "wavey_capes", name: "Wavey Capes", description: "Capes sway while you move", category: Category::Features, enabled: false },
        ModuleState { id: "xp_stacks", name: "XP Stacks", description: "Draws one XP orb per cluster", category: Category::Rendering, enabled: false },
        ModuleState { id: "hitbox", name: "Hitbox", description: "Hitbox turns red when an entity is in range", category: Category::Rendering, enabled: false },
        ModuleState { id: "fog_customizer", name: "Fog Customizer", description: "Fog start/end or no fog", category: Category::Rendering, enabled: false },
        ModuleState { id: "colour_tone", name: "ColourTone", description: "Tints the whole screen", category: Category::Rendering, enabled: false },
        ModuleState { id: "framepacing", name: "Framepacing", description: "Even frame times (precise limiter)", category: Category::Performance, enabled: false },
        ModuleState { id: "hud_blockinfo", name: "Block Info", description: "Block you are looking at", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_subtitles", name: "Subtitles", description: "Turns on vanilla sound subtitles", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_texturepack", name: "Texture Pack", description: "Active resource packs", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_serverip", name: "Server IP", description: "Address of the server", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_scoreboard", name: "Scoreboard", description: "Move, scale or hide the scoreboard", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_bossbar", name: "Bossbar", description: "Move, scale or hide boss bars", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_stopwatch", name: "Stopwatch", description: "Start/stop and reset keys in Controls", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_arrows", name: "Arrow Counter", description: "Arrows in your inventory", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_totems", name: "Totem Counter", description: "Totems in your inventory", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_biome", name: "Biome", description: "Biome you are in", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_helditem", name: "Held Item Tooltips", description: "Move or hide the item name above the hotbar", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_healthbar", name: "Health Bar", description: "Glass health bar", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_armorbar", name: "Armor Bar", description: "Glass armor bar", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_saturation", name: "Saturation", description: "AppleSkin-style saturation and food preview", category: Category::Hud, enabled: false },
        ModuleState { id: "motion_blur", name: "Motion Blur", description: "Smooth blur while moving (OpenGL, not VulkanMod)", category: Category::Rendering, enabled: false },
        ModuleState { id: "anti_aliasing", name: "Anti-Aliasing", description: "Smooths jagged edges (FXAA, not VulkanMod)", category: Category::Rendering, enabled: false },
        ModuleState { id: "item_physics", name: "Item Physics", description: "Dropped items lie on the ground", category: Category::Rendering, enabled: false },
        ModuleState { id: "skin_3d", name: "3D Skins", description: "Outer skin layers become real 3D voxels", category: Category::Rendering, enabled: false },
        ModuleState { id: "shadow_mapping", name: "Shadow Mapping", description: "Shadow optimizer: fewer entity shadows", category: Category::Performance, enabled: false },
        ModuleState { id: "adaptive_sim", name: "Adaptive Sim Distance", description: "Adjusts simulation distance to hold FPS", category: Category::Performance, enabled: false },
        ModuleState { id: "hud_tps", name: "TPS Counter", description: "Server ticks per second (estimated)", category: Category::Hud, enabled: false },
        ModuleState { id: "toggle_sneak", name: "Toggle Sneak", description: "Press the sneak key once to keep sneaking", category: Category::Features, enabled: false },
        ModuleState { id: "better_chat", name: "Better Chat", description: "No report marks, no chat errors, smooth chat, chat heads", category: Category::Features, enabled: false },
        ModuleState { id: "mouse_scroll", name: "Mouse Scroll", description: "Smooth scrolling in lists and menus", category: Category::Features, enabled: false },
        ModuleState { id: "coldswires", name: "ColdSwires", description: "Download shaders, datapacks and resource packs; manage mods", category: Category::Features, enabled: true },
        ModuleState { id: "nick_hider", name: "Nick Hider", description: "Replaces your name in chat, nametags and the tab list", category: Category::Features, enabled: false },
        ModuleState { id: "replay_mod", name: "Replay Mod", description: "Quietly records servers into the Replays folder (open them from the title screen)", category: Category::Features, enabled: true },
        ModuleState { id: "hud_shaderpack", name: "Shader Pack", description: "Active shader pack (Iris)", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_compass", name: "Compass", description: "Compass strip with N/E/S/W and degrees", category: Category::Hud, enabled: false },
        ModuleState { id: "hud_recovery", name: "Recovery Compass", description: "Compass strip pointing to your last death", category: Category::Hud, enabled: false },
    ]
}

pub fn toggle(mods: &mut [ModuleState], id: &str) -> Option<bool> {
    if let Some(m) = mods.iter_mut().find(|m| m.id == id) {
        m.enabled = !m.enabled;
        return Some(m.enabled);
    }
    None
}

pub fn set_enabled(mods: &mut [ModuleState], id: &str, on: bool) -> bool {
    if let Some(m) = mods.iter_mut().find(|m| m.id == id) {
        m.enabled = on;
        return true;
    }
    false
}
