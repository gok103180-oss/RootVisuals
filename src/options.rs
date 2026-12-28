//! Настройки отдельных функций: у каждой список значений, хранится номер.
use crate::config::Module::{self, *};

pub struct Opt {
    pub module: Module,
    pub key: &'static str,
    pub label: &'static str,
    pub values: &'static [&'static str],
    pub default: u8,
}

macro_rules! options {
    ($($m:ident $key:literal $label:literal [$($v:literal),*] $d:literal;)*) => {
        &[$(Opt { module: $m, key: $key, label: $label, values: &[$($v),*], default: $d },)*]
    };
}

pub const OPTIONS: &[Opt] = options! {
    Trail "style" "Style" ["Back", "Feet"] 0;
    Trail "width" "Width" ["Narrow", "Normal", "Wide", "Huge"] 2;
    Trail "length" "Length" ["Short", "Normal", "Long"] 1;
    Orbit "count" "Orbs" ["1", "2", "3", "4", "5"] 2;
    Orbit "speed" "Speed" ["Slow", "Normal", "Fast"] 1;
    Orbit "radius" "Radius" ["0.6", "1.0", "1.5"] 1;
    Orbit "size" "Size" ["Small", "Normal", "Big"] 1;
    TimeChanger "time" "Time" ["Morning", "Day", "Sunset", "Night", "Midnight"] 1;
    TimeChanger "mode" "Mode" ["World (cheats)", "Screen tint"] 0;
    JumpCircle "size" "Size" ["Small", "Normal", "Big"] 1;
    LandCircle "size" "Size" ["Small", "Normal", "Big"] 1;
    Particles "count" "Count" ["6", "10", "16", "24"] 1;
    WorldParticles "count" "Amount" ["30", "60", "120"] 1;
    WorldParticles "size" "Size" ["1", "2", "3"] 1;
    WorldParticles "speed" "Fall speed" ["Slow", "Normal", "Fast"] 1;
    HitBubble "size" "Size" ["Small", "Normal", "Big"] 1;
    HitMarker "time" "Duration" ["Short", "Normal", "Long"] 1;
    Shake "power" "Strength" ["Light", "Normal", "Strong"] 1;
    BlockOverlay "width" "Line width" ["1", "2", "3"] 0;
    ChunkBorder "height" "Height" ["Low", "Normal", "High"] 1;
    SpeedLines "count" "Lines" ["14", "28", "48"] 1;
    LowHealth "below" "Warn below HP" ["4", "6", "8", "10"] 1;
    FoodWarn "below" "Warn below food" ["4", "6", "10", "14"] 1;
    Dim "power" "Strength" ["Light", "Medium", "Strong"] 1;
    Vignette "power" "Strength" ["Light", "Medium", "Strong"] 1;
    Glow "power" "Strength" ["Light", "Medium", "Strong"] 1;
    Glow "speed" "Pulse speed" ["Slow", "Normal", "Fast"] 1;
    Cinema "height" "Bar height" ["Thin", "Normal", "Tall"] 1;
    Minimap "size" "Size" ["64", "80", "112"] 1;
    Minimap "shape" "Shape" ["Square", "Round"] 0;
    FarTerrain "distance" "Distance" ["64", "128", "256"] 1;
};
