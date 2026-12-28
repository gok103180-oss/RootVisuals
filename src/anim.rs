//! Плавность: появление и исчезание функций, значения HUD и цвета темы.
use crate::config::{Config, Module};
use horizon_mod_sdk::{game, input};

pub const KEY_NAMES: [&str; 6] = [
    "key.forward", "key.left", "key.back", "key.right", "key.attack", "key.use",
];

#[derive(Default)]
pub struct Anim {
    level: Vec<f32>,
    pub health: f32,
    pub food: f32,
    /// Подсветка клавиш в Keystrokes.
    pub keys: [f32; 6],
    /// Фон, акцент, текст.
    pub colors: Option<[u32; 3]>,
}

/// Доля пути к цели за кадр: одинаково при любом FPS.
pub fn toward(value: f32, target: f32, rate: f32, seconds: f32) -> f32 {
    let next = value + (target - value) * (1.0 - (-rate * seconds).exp());
    if (next - target).abs() < 0.005 { target } else { next }
}

fn mix(from: u32, to: u32, part: f32) -> u32 {
    let channel = |shift: u32| {
        let (a, b) = ((from >> shift & 255) as f32, (to >> shift & 255) as f32);
        let mut v = a + (b - a) * part;
        // Округляем в сторону цели, иначе цвет застревает рядом с ней.
        v = if b > a { v.ceil() } else { v.floor() };
        (v as u32) << shift
    };
    channel(16) | channel(8) | channel(0)
}

impl Anim {
    pub fn age(&mut self, cfg: &Config, seconds: f32) {
        self.level.resize(Module::ALL.len(), 0.0);
        for m in Module::ALL {
            let level = &mut self.level[*m as usize];
            let step = seconds * 4.5;
            *level = if cfg.is_on(*m) {
                (*level + step).min(1.0)
            } else {
                (*level - step).max(0.0)
            };
        }
        if let Some(p) = game::get_player() {
            self.health = toward(self.health, p.health, 10.0, seconds);
            self.food = toward(self.food, p.food as f32, 10.0, seconds);
        }
        for (key, name) in self.keys.iter_mut().zip(KEY_NAMES) {
            let down = input::mapping(name).is_some_and(|m| m.down);
            *key = if down { 1.0 } else { toward(*key, 0.0, 12.0, seconds) };
        }
        let (name, back, accent, ink) = cfg.theme();
        let accent = if name == "Rainbow" { self.colors.map_or(0, |c| c[1]) } else { accent };
        let goal = [back, accent, ink];
        let part = 1.0 - (-8.0 * seconds).exp();
        let now = self.colors.unwrap_or(goal);
        self.colors = Some([0, 1, 2].map(|i| mix(now[i], goal[i], part)));
    }

    /// Уровни появления по функциям, со сглаженными краями.
    pub fn levels(&self) -> Vec<f32> {
        self.level.iter().map(|t| t * t * (3.0 - 2.0 * t)).collect()
    }
}
