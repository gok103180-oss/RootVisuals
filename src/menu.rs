//! ClickGUI: три колонки, скруглённые панели и курсор, управляемый взглядом.
use crate::{
    config::{Config, Module},
    draw::Canvas,
};
use horizon_mod_sdk::render::{self, Point, QuadShape, Shape};

const TABS: [(&str, &[Module]); 4] = [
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
        "INFO",
        &[
            Module::Compass,
            Module::Chunk,
            Module::Nether,
            Module::Stats,
            Module::Combo,
            Module::DeathPoint,
            Module::Waypoint,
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
            Module::FarTerrain,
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
            Module::JumpCircle,
            Module::Trail,
            Module::Particles,
            Module::Damage,
            Module::Cinema,
        ],
    ),
];

const COLUMN: f32 = 112.0;
const GAP: f32 = 6.0;
const HEADER: f32 = 22.0;
const ROW: f32 = 15.0;
const WIDTH: f32 = COLUMN * 4.0 + GAP * 3.0;
const HEIGHT: f32 = HEADER + ROW * 10.0 + 6.0;

#[derive(Clone, Copy, PartialEq)]
pub enum Hit {
    Toggle(Module),
    Theme,
    Close,
}

#[derive(Default)]
pub struct Menu {
    pub open: bool,
    tab: usize,
    row: usize,
    /// Курсор относительно левого верхнего угла экрана.
    cursor: (f32, f32),
    look: Option<(f32, f32)>,
}

impl Menu {
    pub fn reset(&mut self, w: f32, h: f32) {
        self.cursor = (w / 2.0, h / 2.0);
        self.look = None;
    }
    /// Поворот камеры двигает курсор.
    pub fn look(&mut self, yaw: f32, pitch: f32, w: f32, h: f32) {
        if let Some((old_yaw, old_pitch)) = self.look {
            let dx = (yaw - old_yaw + 540.0).rem_euclid(360.0) - 180.0;
            self.cursor.0 = (self.cursor.0 + dx * 4.0).clamp(0.0, w);
            self.cursor.1 = (self.cursor.1 + (pitch - old_pitch) * 4.0).clamp(0.0, h);
        }
        self.look = Some((yaw, pitch));
    }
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

    fn origin(w: f32, h: f32) -> (f32, f32) {
        (((w - WIDTH) / 2.0).floor(), ((h - HEIGHT) / 2.0).floor())
    }

    /// Что сейчас под курсором.
    pub fn hit(&self, w: f32, h: f32) -> Option<Hit> {
        let (x, y) = Self::origin(w, h);
        let (cx, cy) = self.cursor;
        let inside = |rx: f32, ry: f32, rw: f32, rh: f32| {
            cx >= rx && cx < rx + rw && cy >= ry && cy < ry + rh
        };
        if inside(x + WIDTH - 16.0, y - 20.0, 16.0, 16.0) {
            return Some(Hit::Close);
        }
        if inside(x, y + HEIGHT + 6.0, COLUMN, 18.0) {
            return Some(Hit::Theme);
        }
        for (i, (_, modules)) in TABS.iter().enumerate() {
            let col = x + i as f32 * (COLUMN + GAP);
            for (j, module) in modules.iter().enumerate() {
                if inside(col, y + HEADER + j as f32 * ROW, COLUMN, ROW) {
                    return Some(Hit::Toggle(*module));
                }
            }
        }
        None
    }

    pub fn draw(&self, c: &mut Canvas, cfg: &Config, w: f32, h: f32) {
        let (x, y) = Self::origin(w, h);
        let (panel, ink, off, hover) = if cfg.white {
            (0xF4F4_F4F4, 0x10_1010, 0xFFC4_C4C4, 0x1800_0000)
        } else {
            (0xF40C_0C0C, 0xF4_F4F4, 0xFF34_3434, 0x20FF_FFFF)
        };
        let solid = 0xFF00_0000 | ink;
        let knob_on = 0xFF00_0000 | (ink ^ 0xFF_FFFF);
        let over = self.hit(w, h);

        c.text(x + 2.0, y - 15.0, "ROOTVISUALS", 0xFF_FFFF);
        rounded(c, x + WIDTH - 16.0, y - 20.0, 16.0, 16.0, 5.0, panel);
        c.text(x + WIDTH - 11.0, y - 16.0, "x", ink);

        for (i, (name, modules)) in TABS.iter().enumerate() {
            let col = x + i as f32 * (COLUMN + GAP);
            rounded(c, col, y, COLUMN, HEIGHT, 7.0, panel);
            c.text(col + (COLUMN - render::text_width(name)) / 2.0, y + 7.0, name, ink);
            c.fill(col + 8.0, y + HEADER - 3.0, COLUMN - 16.0, 1.0, off);
            for (j, module) in modules.iter().enumerate() {
                let ry = y + HEADER + j as f32 * ROW;
                if over == Some(Hit::Toggle(*module)) || (i == self.tab && j == self.row) {
                    rounded(c, col + 3.0, ry, COLUMN - 6.0, ROW - 1.0, 4.0, hover);
                }
                let on = cfg.is_on(*module);
                c.text(col + 8.0, ry + 4.0, module.title(), if on { ink } else { 0x80_8080 });
                let sx = col + COLUMN - 26.0;
                rounded(c, sx, ry + 3.0, 18.0, 9.0, 4.5, if on { solid } else { off });
                let kx = if on { sx + 10.0 } else { sx + 1.0 };
                let knob = if on { knob_on } else { solid };
                rounded(c, kx, ry + 4.0, 7.0, 7.0, 3.5, knob);
            }
        }

        rounded(c, x, y + HEIGHT + 6.0, COLUMN, 18.0, 6.0, panel);
        let theme = if cfg.white { "Theme: White" } else { "Theme: Black" };
        c.text(x + 8.0, y + HEIGHT + 11.0, theme, ink);

        // Курсор: белый кружок в чёрной обводке.
        let (cx, cy) = self.cursor;
        rounded(c, cx - 3.5, cy - 3.5, 7.0, 7.0, 3.5, 0xFF00_0000);
        rounded(c, cx - 2.5, cy - 2.5, 5.0, 5.0, 2.5, 0xFFFF_FFFF);
    }
}

fn quad(c: &mut Canvas, x0: f32, x1: f32, y0: f32, x2: f32, x3: f32, y1: f32, color: u32) {
    let p = |x, y| Point { x, y };
    c.out.push(Shape::Quad(QuadShape {
        corners: (p(x0, y0), p(x1, y0), p(x2, y1), p(x3, y1)),
        color,
    }));
}

/// Прямоугольник со скруглёнными углами из горизонтальных трапеций.
fn rounded(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, r: f32, color: u32) {
    // (высота от края, отступ сбоку) в долях радиуса.
    const ARC: [(f32, f32); 4] = [(0.0, 1.0), (0.134, 0.5), (0.5, 0.134), (1.0, 0.0)];
    for pair in ARC.windows(2) {
        let ((ya, ia), (yb, ib)) = (pair[0], pair[1]);
        let (ya, ia, yb, ib) = (ya * r, ia * r, yb * r, ib * r);
        quad(c, x + ia, x + w - ia, y + ya, x + w - ib, x + ib, y + yb, color);
        quad(c, x + ib, x + w - ib, y + h - yb, x + w - ia, x + ia, y + h - ya, color);
    }
    if h > 2.0 * r {
        quad(c, x, x + w, y + r, x + w, x, y + h - r, color);
    }
}
