//! Настройки функций и общие: список значений, хранится номер выбранного.
//! Два значения — переключатель, больше — ползунок, "color" — палитра.
use crate::config::Module::{self, *};

pub struct Opt {
    /// None — общая настройка.
    pub module: Option<Module>,
    pub key: &'static str,
    pub label: &'static str,
    pub values: &'static [&'static str],
    pub default: u8,
}

macro_rules! options {
    ($($m:expr, $key:literal $label:literal $values:expr, $d:literal;)*) => {
        &[$(Opt { module: $m, key: $key, label: $label, values: $values, default: $d },)*]
    };
}

/// Цвета: первый берётся из темы.
pub const COLORS: &[&str] = &[
    "Theme", "White", "Red", "Orange", "Yellow", "Green", "Cyan", "Blue", "Purple", "Pink", "Rainbow",
];
const RGB: [u32; 9] = [
    0xFF_FFFF, 0xFF_4040, 0xFF_9530, 0xFF_E040, 0x50_E070, 0x40_E0F0, 0x50_80FF, 0xA8_60FF,
    0xFF_70C8,
];

/// Цвет по номеру из COLORS; `theme` — акцент темы, `time` — для радуги.
pub fn rgb(index: usize, theme: u32, time: f32) -> u32 {
    match index {
        0 => theme,
        10 => rainbow(time),
        i => RGB[(i - 1).min(RGB.len() - 1)],
    }
}

pub fn rainbow(time: f32) -> u32 {
    let h = (time * 0.15).fract() * 6.0;
    let x = ((1.0 - (h % 2.0 - 1.0).abs()) * 255.0) as u32;
    let (r, g, b) = match h as u32 {
        0 => (255, x, 0),
        1 => (x, 255, 0),
        2 => (0, 255, x),
        3 => (0, x, 255),
        4 => (x, 0, 255),
        _ => (255, 0, x),
    };
    r << 16 | g << 8 | b
}

/// (название, фон панели, акцент, текст)
pub const THEMES: &[(&str, u32, u32, u32)] = &[
    ("Black", 0x0A_0A0A, 0xFF_FFFF, 0xFF_FFFF),
    ("White", 0xF4_F4F4, 0x10_1010, 0x10_1010),
    ("Midnight", 0x0B_1024, 0x6C_8CFF, 0xE8_ECFF),
    ("Crimson", 0x1A_0508, 0xFF_3B55, 0xFF_E8EA),
    ("Emerald", 0x05_1810, 0x35_E090, 0xE6_FFF2),
    ("Violet", 0x14_0A20, 0xB0_6CFF, 0xF2_E8FF),
    ("Sunset", 0x22_100A, 0xFF_8A3D, 0xFF_F0E4),
    ("Ocean", 0x04_141C, 0x2F_D0E8, 0xE4_FBFF),
    ("Rose", 0x22_0E18, 0xFF_7AB6, 0xFF_ECF5),
    ("Gold", 0x16_1205, 0xFF_CC33, 0xFF_F6DC),
    ("Mint", 0xE8_FFF5, 0x10_8F65, 0x0C_2A20),
    ("Sakura", 0xFF_EEF4, 0xD9_4A80, 0x3A_1224),
    ("Matrix", 0x00_0800, 0x20_FF50, 0xB0_FFC0),
    ("Ice", 0x10_1C28, 0x9C_E0FF, 0xF0_FAFF),
    ("Rainbow", 0x0E_0E12, 0x00_0000, 0xFF_FFFF),
];

pub const OPTIONS: &[Opt] = options! {
    None, "theme" "Theme" &["0","1","2","3","4","5","6","7","8","9","10","11","12","13","14"], 0;
    None, "alpha" "Panel alpha" &["30%", "50%", "70%", "85%", "100%"], 3;
    None, "fov" "Game FOV" &["30","40","50","60","70","80","90","100","110"], 4;
    None, "view" "F5 camera" &["1st person", "Back", "Front"], 0;

    Some(Crosshair), "style" "Style" &["plus", "dot", "square", "circle", "x"], 0;
    Some(Crosshair), "size" "Size" &["2", "3", "4", "6", "8", "10"], 2;
    Some(Crosshair), "gap" "Gap" &["0", "2", "3", "5", "8"], 2;
    Some(Crosshair), "color" "Color" COLORS, 1;
    Some(Zoom), "factor" "Zoom" &["x2", "x3", "x4", "x6", "x8"], 2;
    Some(Trail), "style" "Style" &["Back", "Feet"], 0;
    Some(Trail), "width" "Width" &["Narrow", "Normal", "Wide", "Huge"], 2;
    Some(Trail), "length" "Length" &["Short", "Normal", "Long"], 1;
    Some(Trail), "color" "Color" COLORS, 0;
    Some(Orbit), "count" "Orbs" &["1", "2", "3", "4", "5"], 2;
    Some(Orbit), "speed" "Speed" &["Slow", "Normal", "Fast"], 1;
    Some(Orbit), "radius" "Radius" &["0.6", "1.0", "1.5"], 1;
    Some(Orbit), "size" "Size" &["Small", "Normal", "Big"], 1;
    Some(Orbit), "color" "Color" COLORS, 0;
    Some(TimeChanger), "time" "Time" &["Morning", "Day", "Sunset", "Night", "Midnight"], 1;
    Some(TimeChanger), "mode" "Mode" &["World (cheats)", "Screen tint"], 0;
    Some(JumpCircle), "size" "Size" &["Small", "Normal", "Big"], 1;
    Some(JumpCircle), "color" "Color" COLORS, 0;
    Some(LandCircle), "size" "Size" &["Small", "Normal", "Big"], 1;
    Some(LandCircle), "color" "Color" COLORS, 0;
    Some(Footprints), "color" "Color" COLORS, 0;
    Some(Particles), "count" "Count" &["6", "10", "16", "24"], 1;
    Some(Particles), "color" "Color" COLORS, 0;
    Some(WorldParticles), "count" "Amount" &["30", "60", "120"], 1;
    Some(WorldParticles), "size" "Size" &["1", "2", "3"], 1;
    Some(WorldParticles), "speed" "Fall speed" &["Slow", "Normal", "Fast"], 1;
    Some(WorldParticles), "color" "Color" COLORS, 1;
    Some(Fireflies), "count" "Amount" &["12", "24", "48"], 1;
    Some(Fireflies), "color" "Color" COLORS, 4;
    Some(Stars), "count" "Amount" &["20", "40", "80"], 1;
    Some(HitBubble), "size" "Size" &["Small", "Normal", "Big"], 1;
    Some(HitBubble), "color" "Color" COLORS, 0;
    Some(HitMarker), "time" "Duration" &["Short", "Normal", "Long"], 1;
    Some(Shake), "power" "Strength" &["Light", "Normal", "Strong"], 1;
    Some(SwordSlash), "color" "Color" COLORS, 0;
    Some(ClickRipple), "color" "Color" COLORS, 0;
    Some(BlockOverlay), "width" "Line width" &["1", "2", "3"], 0;
    Some(BlockOverlay), "fill" "Fill" &["Off", "On"], 1;
    Some(BlockOverlay), "color" "Color" COLORS, 0;
    Some(ChunkBorder), "height" "Height" &["Low", "Normal", "High"], 1;
    Some(ChunkBorder), "color" "Color" COLORS, 0;
    Some(Trajectory), "color" "Color" COLORS, 8;
    Some(PlaceEffect), "color" "Color" COLORS, 0;
    Some(BreakEffect), "color" "Color" COLORS, 0;
    Some(ChinaHat), "color" "Color" COLORS, 0;
    Some(ChinaHat), "size" "Size" &["Small", "Normal", "Big"], 1;
    Some(Halo), "color" "Color" COLORS, 4;
    Some(Wings), "color" "Color" COLORS, 0;
    Some(Wings), "size" "Size" &["Small", "Normal", "Big"], 1;
    Some(AuraRings), "color" "Color" COLORS, 0;
    Some(Spiral), "color" "Color" COLORS, 0;
    Some(SpeedLines), "count" "Lines" &["14", "28", "48"], 1;
    Some(LowHealth), "below" "Warn below HP" &["4", "6", "8", "10"], 1;
    Some(Heartbeat), "below" "Below HP" &["4", "6", "8", "10"], 2;
    Some(FoodWarn), "below" "Below food" &["4", "6", "10", "14"], 1;
    Some(Dim), "power" "Strength" &["Light", "Medium", "Strong"], 1;
    Some(Vignette), "power" "Strength" &["Light", "Medium", "Strong"], 1;
    Some(Glow), "power" "Strength" &["Light", "Medium", "Strong"], 1;
    Some(Glow), "speed" "Pulse speed" &["Slow", "Normal", "Fast"], 1;
    Some(Cinema), "height" "Bar height" &["Thin", "Normal", "Tall"], 1;
    Some(Minimap), "size" "Size" &["64", "80", "112"], 1;
    Some(Minimap), "shape" "Shape" &["Square", "Round"], 0;
    Some(FarTerrain), "distance" "Distance" &["64", "128", "256"], 1;
    Some(Afterimage), "color" "Color" COLORS, 0;
    Some(Hitbox), "color" "Color" COLORS, 1;
    Some(LookArrow), "color" "Color" COLORS, 0;
    Some(Breadcrumbs), "color" "Color" COLORS, 4;
    Some(Rain), "count" "Amount" &["40", "80", "140"], 1;
    Some(Rain), "color" "Color" COLORS, 7;
    Some(Sakura), "count" "Amount" &["20", "40", "80"], 1;
    Some(Sakura), "color" "Color" COLORS, 9;
    Some(Bubbles), "count" "Amount" &["15", "30", "60"], 1;
    Some(Bubbles), "color" "Color" COLORS, 6;
    Some(AimPoint), "color" "Color" COLORS, 2;
    Some(ReachCircle), "color" "Color" COLORS, 0;
    Some(Aurora), "color" "Color" COLORS, 0;
    Some(Matrix), "color" "Color" COLORS, 5;
    Some(BreakReminder), "every" "Every, min" &["15", "30", "60"], 1;
    Some(Optimizer), "mode" "Mode" &["Low FPS only", "Always"], 1;
    Some(Optimizer), "below" "Low FPS is" &["30", "45", "60", "90"], 1;
    Some(RuneCircle), "color" "Color" COLORS, 0;
    Some(Comets), "color" "Color" COLORS, 6;
    Some(Hearts), "color" "Color" COLORS, 9;
    Some(Strike), "color" "Color" COLORS, 6;
    Some(SpeedRing), "color" "Color" COLORS, 0;
    Some(Waypoint), "color" "New color" COLORS, 2;
    Some(Waypoint), "beam" "Beam" &["Off", "On"], 1;
    Some(Crown), "color" "Color" COLORS, 4;
    Some(Horns), "color" "Color" COLORS, 2;
    Some(Tail), "color" "Color" COLORS, 0;
    Some(Cape), "color" "Color" COLORS, 2;
    Some(BackSwords), "color" "Color" COLORS, 6;
    Some(StarCrown), "color" "Color" COLORS, 4;
    Some(Saturn), "color" "Color" COLORS, 0;
    Some(Shield), "color" "Color" COLORS, 6;
    Some(Pillar), "color" "Color" COLORS, 0;
    Some(Tornado), "color" "Color" COLORS, 1;
    Some(Pentagram), "color" "Color" COLORS, 2;
    Some(Sonar), "color" "Color" COLORS, 5;
    Some(Shadow), "color" "Color" COLORS, 0;
    Some(Sparks), "color" "Color" COLORS, 3;
    Some(Butterflies), "color" "Color" COLORS, 9;
    Some(Grid), "color" "Color" COLORS, 0;
    Some(Lanterns), "color" "Color" COLORS, 3;
    Some(Embers), "color" "Color" COLORS, 3;
    Some(Leaves), "color" "Color" COLORS, 3;
    Some(CompassRing), "color" "Color" COLORS, 1;
    Some(Meteors), "color" "Color" COLORS, 1;
    Some(Fireworks), "color" "Color" COLORS, 0;
    Some(Scanlines), "color" "Color" COLORS, 0;
    Some(Frost), "color" "Color" COLORS, 6;
    Some(Grain), "color" "Color" COLORS, 1;
    Some(ScreenDrops), "color" "Color" COLORS, 6;
    Some(Corners), "color" "Color" COLORS, 0;
    Some(Warp), "color" "Color" COLORS, 1;
    Some(Waves), "color" "Color" COLORS, 7;
    Some(Equalizer), "color" "Color" COLORS, 0;
};
