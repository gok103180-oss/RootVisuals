//! Своё чёрно-белое меню поверх игры.
use crate::{
    config::{Config, Module},
    draw::Canvas,
};

const TABS: [(&str, &[Module]); 3] = [
    (
        "HUD",
        &[
            Module::Watermark,
            Module::ModuleList,
            Module::Fps,
            Module::Coords,
            Module::Direction,
            Module::Speed,
            Module::Time,
        ],
    ),
    (
        "PLAYER",
        &[
            Module::Status,
            Module::Item,
            Module::Block,
            Module::Keystrokes,
            Module::Minimap,
        ],
    ),
    (
        "VISUAL",
        &[
            Module::Crosshair,
            Module::HitMarker,
            Module::LowHealth,
            Module::Shake,
            Module::Zoom,
        ],
    ),
];

#[derive(Default)]
pub struct Menu {
    pub open: bool,
    tab: usize,
    row: usize,
}

impl Menu {
    pub fn step(&mut self, by: isize) {
        let len = TABS[self.tab].1.len() as isize;
        self.row = (self.row as isize + by).rem_euclid(len) as usize;
    }
    pub fn tab(&mut self, by: isize) {
        self.tab = (self.tab as isize + by).rem_euclid(TABS.len() as isize) as usize;
        self.row = 0;
    }
    pub fn selected(&self) -> Module {
        TABS[self.tab].1[self.row]
    }

    pub fn draw(&self, c: &mut Canvas, cfg: &Config, w: f32, h: f32) {
        let (width, height) = (200.0, 172.0);
        let (x, y) = (((w - width) / 2.0).floor(), ((h - height) / 2.0).floor());
        let back = if cfg.white { 0xF0FF_FFFF } else { 0xF008_0808 };
        let ink = c.ink;
        let solid = 0xFF00_0000 | ink;
        let inverse = ink ^ 0xFF_FFFF;
        c.fill(x - 1.0, y - 1.0, width + 2.0, height + 2.0, solid);
        c.fill(x, y, width, height, back);
        c.text(x + 8.0, y + 7.0, "ROOTVISUALS", ink);
        c.fill(x + 8.0, y + 19.0, width - 16.0, 1.0, solid);
        for (i, (name, _)) in TABS.iter().enumerate() {
            let tx = x + 8.0 + i as f32 * 62.0;
            let active = i == self.tab;
            if active {
                c.fill(tx, y + 24.0, 60.0, 13.0, solid);
            }
            c.text(tx + 6.0, y + 27.0, name, if active { inverse } else { ink });
        }
        for (i, module) in TABS[self.tab].1.iter().enumerate() {
            let ry = y + 42.0 + i as f32 * 15.0;
            let selected = i == self.row;
            let color = if selected { inverse } else { ink };
            if selected {
                c.fill(x + 6.0, ry, width - 12.0, 13.0, solid);
            }
            c.text(x + 10.0, ry + 3.0, module.title(), color);
            let state = if cfg.is_on(*module) { "ON" } else { "OFF" };
            c.text(x + width - 30.0, ry + 3.0, state, color);
        }
        c.text(x + 8.0, y + height - 14.0, "Arrows / Enter / RShift", 0x80_8080);
    }
}
