//! Компас, метки, статистика, комбо, вспышка урона, киношные полосы.
use crate::{config::Module, draw::Canvas, effects::Camera};
use horizon_mod_sdk::render;

#[derive(Default)]
pub struct Extra {
    pub death: Option<[f64; 3]>,
    pub waypoint: Option<[f64; 3]>,
    pub deaths: u32,
    pub jumps: u32,
    pub distance: f64,
    pub combo: u32,
    combo_left: f32,
    damage: f32,
    /// Перезарядка удара: прошло и всего, секунды.
    pub swing_time: (f32, f32),
    /// Перезарядка жемчуга и подобного: осталось секунд.
    pub item_wait: f32,
    health: f32,
}

impl Extra {
    pub fn click(&mut self) {
        self.combo += 1;
        self.combo_left = 2.0;
    }
    /// Скорость атаки берётся по названию оружия (без учёта чар и эффектов).
    pub fn attack(&mut self, item: Option<&str>) {
        let item = item.unwrap_or("");
        let speed = if item.ends_with("_sword") {
            1.6
        } else if item.ends_with("_axe") && !item.ends_with("pickaxe") {
            0.9
        } else if item.ends_with("pickaxe") {
            1.2
        } else if item.ends_with("shovel") || item.ends_with("trident") {
            1.0
        } else if item.ends_with("mace") {
            0.6
        } else {
            4.0
        };
        self.swing_time = (0.0, 1.0 / speed);
    }
    pub fn used(&mut self, item: &str) {
        if item.ends_with("ender_pearl") && self.item_wait <= 0.0 {
            self.item_wait = 1.0;
        }
    }
    pub fn age(&mut self, seconds: f32) {
        self.swing_time.0 += seconds;
        self.item_wait = (self.item_wait - seconds).max(0.0);
        self.combo_left -= seconds;
        if self.combo_left <= 0.0 {
            self.combo = 0;
        }
        self.damage = (self.damage - seconds * 2.0).max(0.0);
    }
    /// Следит за уроном и смертью, раз в тик.
    pub fn health(&mut self, health: f32, at: [f64; 3]) {
        if health < self.health {
            self.damage = 1.0;
        }
        if health <= 0.0 && self.health > 0.0 {
            self.death = Some(at);
            self.deaths += 1;
        }
        self.health = health;
    }

    /// Вспышка урона и киношные полосы.
    pub fn overlay(
        &self,
        c: &mut Canvas,
        enabled: impl Fn(Module) -> bool,
        cinema: usize,
        w: f32,
        h: f32,
    ) {
        if enabled(Module::Cinema) {
            let bar = (h * [0.05, 0.09, 0.15][cinema]).floor();
            c.fill(0.0, 0.0, w, bar, 0xFF00_0000);
            c.fill(0.0, h - bar, w, bar, 0xFF00_0000);
        }
        if enabled(Module::Damage) && self.damage > 0.0 {
            let color = 0x00FF_FFFF | ((self.damage * 70.0) as u32) << 24;
            c.fill(0.0, 0.0, w, h, color);
        }
    }

    /// Полоса компаса сверху по центру.
    pub fn compass(&self, c: &mut Canvas, yaw: f32, w: f32) {
        let (width, x) = (160.0, (w - 160.0) / 2.0);
        c.card(x, 4.0, width, 16.0);
        let ink = c.ink;
        for (angle, name) in [
            (0.0, "S"), (45.0, "SW"), (90.0, "W"), (135.0, "NW"),
            (180.0, "N"), (225.0, "NE"), (270.0, "E"), (315.0, "SE"),
        ] {
            let off = (angle - yaw + 540.0_f32).rem_euclid(360.0) - 180.0;
            if off.abs() < 80.0 {
                let text_width = render::text_width(name);
                c.text(w / 2.0 + off - text_width / 2.0, 9.0, name, ink);
            }
        }
        c.fill(w / 2.0, 19.0, 1.0, 4.0, 0xFF00_0000 | ink);
    }

    /// Метка в мире: квадрат и расстояние.
    pub fn marker(&self, c: &mut Canvas, camera: &Camera, at: [f64; 3], from: [f64; 3], name: &str) {
        let Some((x, y)) = camera.project([at[0], at[1] + 1.0, at[2]]) else {
            return;
        };
        let meters = (at[0] - from[0]).hypot(at[2] - from[2]);
        let label = format!("{name} {meters:.0}m");
        let width = render::text_width(&label) + 6.0;
        let ink = c.ink;
        c.fill(x - 2.0, y - 2.0, 5.0, 5.0, 0xFFFF_FFFF);
        c.fill(x - width / 2.0, y - 15.0, width, 11.0, c.back);
        c.text(x - width / 2.0 + 3.0, y - 13.0, &label, ink);
    }
}
