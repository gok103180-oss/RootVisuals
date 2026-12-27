//! Всё, что рисуется на экране.
use crate::{
    RootVisuals,
    config::{Anchor, Config, Module},
    effects::{Camera, EYE},
};
use horizon_mod_sdk::{
    game, input,
    render::{self, FillShape, ItemShape, Point, Rect, Shape, TextShape},
};

pub struct Canvas {
    pub out: Vec<Shape>,
    pub back: u32,
    pub ink: u32,
    pub white: bool,
}

impl Canvas {
    fn new(cfg: &Config) -> Canvas {
        let a = (cfg.alpha * 255 / 100) << 24;
        Canvas {
            out: Vec::new(),
            back: a | if cfg.white { 0xFF_FFFF } else { 0x00_0000 },
            ink: if cfg.white { 0x00_0000 } else { 0xFF_FFFF },
            white: cfg.white,
        }
    }
    pub fn fill(&mut self, x: f32, y: f32, w: f32, h: f32, color: u32) {
        self.out.push(Shape::Fill(FillShape {
            rect: Rect { x, y, w, h },
            color,
        }));
    }
    pub fn text(&mut self, x: f32, y: f32, text: &str, color: u32) {
        self.out.push(Shape::Text(TextShape {
            text: text.into(),
            at: Point { x, y },
            color,
            centered: false,
            shadow: !self.white && color == 0xFF_FFFF,
        }));
    }
    /// Плашка с линией сверху.
    pub fn card(&mut self, x: f32, y: f32, w: f32, h: f32) {
        self.fill(x, y, w, h, self.back);
        self.fill(x, y, w, 1.0, 0xFF00_0000 | self.ink);
    }
}

/// Раздаёт места в углах так, чтобы блоки не налезали друг на друга.
struct Layout {
    w: f32,
    h: f32,
    used: [f32; 5],
}

impl Layout {
    fn place(&mut self, anchor: Anchor, w: f32, h: f32) -> (f32, f32) {
        let used = &mut self.used[anchor as usize];
        let offset = *used;
        *used += h + 3.0;
        match anchor {
            Anchor::TopLeft => (4.0, 4.0 + offset),
            Anchor::TopRight => (self.w - w - 4.0, 4.0 + offset),
            Anchor::BottomLeft => (4.0, self.h - 4.0 - offset - h),
            Anchor::BottomRight => (self.w - w - 4.0, self.h - 4.0 - offset - h),
            Anchor::Center => ((self.w - w) / 2.0, self.h / 2.0 + 16.0 + offset),
        }
    }
}

fn clock(day_time: u64) -> String {
    let minutes = (day_time % 24000 + 6000) % 24000 * 60 / 1000;
    format!("{:02}:{:02}", minutes / 60, minutes % 60)
}

fn facing(yaw: f32) -> &'static str {
    ["South (+Z)", "West (-X)", "North (-Z)", "East (+X)"]
        [((yaw.rem_euclid(360.0) + 45.0) / 90.0) as usize % 4]
}

pub fn hud(m: &RootVisuals) -> Vec<Shape> {
    let cfg = &m.cfg;
    let mut c = Canvas::new(cfg);
    let (w, h) = render::gui_size();
    let mut layout = Layout { w, h, used: [0.0; 5] };
    let player = game::get_player();
    let ink = c.ink;
    let solid = 0xFF00_0000 | ink;

    // Пока открыто меню, рисуем только его.
    if m.menu.open {
        m.menu.draw(&mut c, cfg, w, h);
        return c.out;
    }

    let zoom = if m.zooming { cfg.zoom } else { 1.0 };
    let fov = 2.0 * ((cfg.fov.to_radians() / 2.0).tan() / zoom).atan().to_degrees();
    m.extra.overlay(&mut c, |md| cfg.is_on(md), w, h);
    m.effects.draw(&mut c, |md| cfg.is_on(md), fov, w, h);

    if let Some(p) = &player {
        let at = [p.x, p.y, p.z];
        let camera = Camera::new([p.x, p.y + EYE, p.z], p.yaw, p.pitch, fov, w, h);
        if cfg.is_on(Module::DeathPoint)
            && let Some(death) = m.extra.death
        {
            m.extra.marker(&mut c, &camera, death, at, "Death");
        }
        if cfg.is_on(Module::Waypoint)
            && let Some(point) = m.extra.waypoint
        {
            m.extra.marker(&mut c, &camera, point, at, "Point");
        }
        if cfg.is_on(Module::Compass) {
            m.extra.compass(&mut c, p.yaw, w);
        }
    }

    // Текстовый блок: вотермарка и информация.
    let mut lines = Vec::new();
    if cfg.is_on(Module::Watermark) {
        lines.push(cfg.name.clone());
    }
    if cfg.is_on(Module::Fps) {
        lines.push(format!("{} FPS", render::frame_stats().fps));
    }
    if let Some(p) = &player {
        if cfg.is_on(Module::Coords) {
            lines.push(format!("XYZ {} {} {}", p.x.floor(), p.y.floor(), p.z.floor()));
        }
        if cfg.is_on(Module::Direction) {
            lines.push(facing(p.yaw).to_string());
        }
        if cfg.is_on(Module::Speed) {
            lines.push(format!("{:.1} b/s", m.speed));
        }
    }
    if let Some(p) = &player {
        if cfg.is_on(Module::Chunk) {
            lines.push(format!(
                "Chunk {} {}",
                (p.x / 16.0).floor(),
                (p.z / 16.0).floor()
            ));
        }
        if cfg.is_on(Module::Nether) {
            let (name, k) = if p.dimension.ends_with("the_nether") {
                ("Overworld", 8.0)
            } else {
                ("Nether", 0.125)
            };
            lines.push(format!("{name} {} {}", (p.x * k).floor(), (p.z * k).floor()));
        }
    }
    if cfg.is_on(Module::Stats) {
        lines.push(format!(
            "Jumps {}  Deaths {}  {:.0}m",
            m.extra.jumps, m.extra.deaths, m.extra.distance
        ));
    }
    if cfg.is_on(Module::Combo) && m.extra.combo > 1 {
        lines.push(format!("Combo x{}", m.extra.combo));
    }
    if cfg.is_on(Module::Time) {
        let s = m.session as u64;
        let world = game::get_clock().map_or_else(String::new, |t| format!("{}  ", clock(t.day_time)));
        lines.push(format!("{world}{}:{:02}", s / 60, s % 60));
    }
    for line in lines {
        let width = render::text_width(&line) + 10.0;
        let (x, y) = layout.place(cfg.places[0], width, 13.0);
        c.fill(x, y, width, 13.0, c.back);
        c.fill(x, y, 2.0, 13.0, solid);
        c.text(x + 6.0, y + 3.0, &line, ink);
    }

    // Status HUD: здоровье и голод в стиле target hud.
    if cfg.is_on(Module::Status)
        && let Some(p) = &player
    {
        let (x, y) = layout.place(cfg.places[1], 110.0, 32.0);
        c.card(x, y, 110.0, 32.0);
        c.text(x + 5.0, y + 5.0, &format!("HP {:.1}", p.health), ink);
        let food = format!("Food {}", p.food);
        c.text(x + 105.0 - render::text_width(&food), y + 5.0, &food, ink);
        for (row, part) in [p.health / 20.0, p.food as f32 / 20.0].into_iter().enumerate() {
            let bar_y = y + 18.0 + row as f32 * 7.0;
            c.fill(x + 5.0, bar_y, 100.0, 4.0, 0x8080_8080);
            c.fill(x + 5.0, bar_y, 100.0 * part.clamp(0.0, 1.0), 4.0, solid);
        }
    }

    // Предмет в руке.
    if cfg.is_on(Module::Item)
        && let Some(item) = input::held()
    {
        let short = item.id.rsplit(':').next().unwrap_or("").replace('_', " ");
        let label = format!("{short} x{}", item.count);
        let width = render::text_width(&label) + 28.0;
        let (x, y) = layout.place(cfg.places[2], width, 20.0);
        c.card(x, y, width, 20.0);
        c.out.push(Shape::Item(ItemShape {
            item: item.id,
            at: Point { x: x + 3.0, y: y + 2.0 },
            scale: 1.0,
        }));
        c.text(x + 23.0, y + 6.0, &label, ink);
    }

    // Блок, на который смотришь.
    if cfg.is_on(Module::Block)
        && let Some(hit) = game::raycast(5.0)
    {
        let short = hit.block.rsplit(':').next().unwrap_or("").replace('_', " ");
        let width = render::text_width(&short) + 12.0;
        let (x, y) = layout.place(cfg.places[3], width, 16.0);
        c.card(x, y, width, 16.0);
        c.text(x + 6.0, y + 4.0, &short, ink);
    }

    if cfg.is_on(Module::Keystrokes) {
        keystrokes(&mut c, &mut layout, cfg);
    }

    let (cx, cy) = ((w / 2.0).floor(), (h / 2.0).floor());
    if cfg.is_on(Module::Crosshair) {
        // После удара прицел расходится и плавно сжимается.
        let (s, g) = (cfg.size, cfg.gap + m.swing * m.swing * 4.0);
        let parts: Vec<[f32; 4]> = match cfg.cross.as_str() {
            "dot" => vec![[-1.0, -1.0, 3.0, 3.0]],
            "square" => vec![
                [-s, -s, s * 2.0 + 1.0, 1.0],
                [-s, s, s * 2.0 + 1.0, 1.0],
                [-s, -s, 1.0, s * 2.0 + 1.0],
                [s, -s, 1.0, s * 2.0 + 1.0],
            ],
            _ => vec![
                [-g - s, 0.0, s, 1.0],
                [g + 1.0, 0.0, s, 1.0],
                [0.0, -g - s, 1.0, s],
                [0.0, g + 1.0, 1.0, s],
            ],
        };
        for [x, y, rw, rh] in parts {
            c.fill(cx + x, cy + y, rw, rh, 0xFFFF_FFFF);
        }
    }
    if m.click_flash > 0.0 {
        for i in 4..8 {
            let i = i as f32;
            for (dx, dy) in [(-i, -i), (i, -i), (-i, i), (i, i)] {
                c.fill(cx + dx, cy + dy, 1.0, 1.0, 0xFFFF_FFFF);
            }
        }
    }

    // Мало здоровья: рамка по краям.
    if cfg.is_on(Module::LowHealth)
        && player.as_ref().is_some_and(|p| p.health > 0.0 && p.health <= 6.0)
    {
        for (x, y, rw, rh) in [
            (0.0, 0.0, w, 3.0),
            (0.0, h - 3.0, w, 3.0),
            (0.0, 0.0, 3.0, h),
            (w - 3.0, 0.0, 3.0, h),
        ] {
            c.fill(x, y, rw, rh, 0xC0FF_FFFF);
        }
    }

    // Список включённых функций.
    if cfg.is_on(Module::ModuleList) {
        let mut names: Vec<(&str, f32)> = Module::ALL
            .iter()
            .filter(|md| cfg.is_on(**md) && **md != Module::ModuleList)
            .map(|md| (md.title(), render::text_width(md.title())))
            .collect();
        names.sort_by(|a, b| b.1.total_cmp(&a.1));
        // Миникарта занимает правый верхний угол.
        let top = if cfg.is_on(Module::Minimap) { 90.0 } else { 0.0 };
        layout.used[Anchor::TopRight as usize] += top;
        for (name, tw) in names {
            let (x, y) = layout.place(Anchor::TopRight, tw + 8.0, 8.0);
            if y > h - 14.0 {
                break;
            }
            c.fill(x, y, tw + 8.0, 11.0, c.back);
            c.fill(x + tw + 6.0, y, 2.0, 11.0, solid);
            c.text(x + 3.0, y + 2.0, name, ink);
        }
    }

    c.out
}

fn keystrokes(c: &mut Canvas, layout: &mut Layout, cfg: &Config) {
    let down = |name: &str| input::mapping(name).is_some_and(|m| m.down);
    let (lmb, rmb) = input::clicks_per_second();
    let (ox, oy) = layout.place(cfg.places[4], 64.0, 58.0);
    let keys = [
        (22.0, 0.0, 20.0, "W".to_string(), "key.forward"),
        (0.0, 22.0, 20.0, "A".to_string(), "key.left"),
        (22.0, 22.0, 20.0, "S".to_string(), "key.back"),
        (44.0, 22.0, 20.0, "D".to_string(), "key.right"),
        (0.0, 44.0, 31.0, format!("L {lmb}"), "key.attack"),
        (33.0, 44.0, 31.0, format!("R {rmb}"), "key.use"),
    ];
    for (x, y, kw, label, mapping) in keys {
        let kh = if y == 44.0 { 14.0 } else { 20.0 };
        let held = down(mapping);
        let solid = 0xFF00_0000 | c.ink;
        let color = if held { solid ^ 0x00FF_FFFF } else { c.ink };
        c.fill(ox + x, oy + y, kw, kh, if held { solid } else { c.back });
        let tw = render::text_width(&label);
        c.text(ox + x + ((kw - tw) / 2.0).floor(), oy + y + ((kh - 8.0) / 2.0).floor(), &label, color & 0xFF_FFFF);
    }
}
