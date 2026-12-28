//! Всё, что рисуется на экране.
use crate::{
    RootVisuals,
    config::{Anchor, Config, Module},
    effects::{self, Camera, EYE},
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

    if m.menu.open {
        m.menu.draw(&mut c, cfg, w, h);
        return c.out;
    }

    let zoom = if m.zooming { cfg.zoom } else { 1.0 };
    let base = (cfg.fov * m.fov_mod).min(140.0);
    let fov = 2.0 * ((base.to_radians() / 2.0).tan() / zoom).atan().to_degrees();
    let camera = player.as_ref().map(|p| {
        let eye = [m.feet[0], m.feet[1] + m.eye, m.feet[2]];
        let wall = (m.menu.view == 2)
            .then(|| game::raycast(4.0))
            .flatten()
            .map(|hit| {
                ((hit.x - eye[0]).powi(2) + (hit.y - eye[1]).powi(2) + (hit.z - eye[2]).powi(2)).sqrt()
            });
        Camera::view(m.menu.view, eye, p.yaw, p.pitch, wall, fov, w, h)
    });
    screen(&mut c, m, w, h);
    m.extra.overlay(&mut c, |md| cfg.is_on(md), cfg.opt(Module::Cinema, "height"), w, h);
    m.effects.draw(&mut c, cfg, camera.as_ref(), w, h);
    if cfg.is_on(Module::SpeedLines) {
        let count = [14, 28, 48][cfg.opt(Module::SpeedLines, "count")];
        effects::speed_lines(&mut c, count, m.speed, m.session, w, h);
    }

    if let (Some(p), Some(camera)) = (&player, &camera) {
        let at = m.feet;
        if cfg.is_on(Module::DeathPoint)
            && let Some(death) = m.extra.death
        {
            m.extra.marker(&mut c, camera, death, at, "Death");
        }
        if cfg.is_on(Module::Waypoint)
            && let Some(point) = m.extra.waypoint
        {
            m.extra.marker(&mut c, camera, point, at, "Point");
        }
        if cfg.is_on(Module::Compass) {
            m.extra.compass(&mut c, p.yaw, w);
        }
        if cfg.is_on(Module::Tracers) {
            for point in [m.extra.death, m.extra.waypoint].into_iter().flatten() {
                if let Some(to) = camera.project([point[0], point[1] + 1.0, point[2]]) {
                    effects::line(&mut c, (w / 2.0, h - 40.0), to, 1.0, 0x90FF_FFFF);
                }
            }
        }
        if cfg.is_on(Module::Orbit) {
            effects::orbit(&mut c, cfg, camera, at, m.session);
        }
        if cfg.is_on(Module::ChunkBorder) {
            let tall = [6.0, 12.0, 32.0][cfg.opt(Module::ChunkBorder, "height")];
            effects::chunk_border(&mut c, camera, at, tall);
        }
        if cfg.is_on(Module::WorldParticles) {
            effects::world_particles(&mut c, cfg, camera, at, m.session);
        }
        if cfg.is_on(Module::BlockOverlay)
            && let Some(hit) = game::raycast(5.0)
        {
            let width = [1.0, 2.0, 3.0][cfg.opt(Module::BlockOverlay, "width")];
            effects::block_box(&mut c, camera, [hit.block_x, hit.block_y, hit.block_z], width);
        }
        if cfg.is_on(Module::Trajectory)
            && let Some(item) = input::held()
        {
            effects::trajectory(&mut c, camera, [at[0], at[1] + m.eye, at[2]], p.yaw, p.pitch, &item.id);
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
        if cfg.is_on(Module::Coords) && !cfg.is_on(Module::Streamer) {
            lines.push(format!("XYZ {} {} {}", p.x.floor(), p.y.floor(), p.z.floor()));
        }
        if cfg.is_on(Module::Angles) {
            let yaw = (p.yaw + 180.0).rem_euclid(360.0) - 180.0;
            lines.push(format!("Yaw {yaw:.1}  Pitch {:.1}", p.pitch));
        }
        if cfg.is_on(Module::Direction) {
            lines.push(facing(p.yaw).to_string());
        }
        if cfg.is_on(Module::Speed) {
            lines.push(format!("{:.1} b/s", m.speed));
        }
    }
    if let Some(p) = &player {
        if cfg.is_on(Module::Chunk) && !cfg.is_on(Module::Streamer) {
            lines.push(format!(
                "Chunk {} {}",
                (p.x / 16.0).floor(),
                (p.z / 16.0).floor()
            ));
        }
        if cfg.is_on(Module::Nether) && !cfg.is_on(Module::Streamer) {
            let (name, k) = if p.dimension.ends_with("the_nether") {
                ("Overworld", 8.0)
            } else {
                ("Nether", 0.125)
            };
            lines.push(format!("{name} {} {}", (p.x * k).floor(), (p.z * k).floor()));
        }
    }
    if cfg.is_on(Module::Day)
        && let Some(t) = game::get_clock()
    {
        lines.push(format!("Day {}", t.day_time / 24000 + 1));
    }
    if cfg.is_on(Module::Stats) {
        lines.push(format!(
            "Jumps {}  Deaths {}  {:.0}m",
            m.extra.jumps, m.extra.deaths, m.extra.distance
        ));
    }
    if cfg.is_on(Module::Combo) && m.extra.combo > 0 {
        lines.push(format!("Crit x{}", m.extra.combo));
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
        let meters = player.as_ref().map_or(0.0, |p| {
            ((hit.x - p.x).powi(2) + (hit.y - p.y - EYE).powi(2) + (hit.z - p.z).powi(2)).sqrt()
        });
        let name = hit.block.rsplit(':').next().unwrap_or("").replace('_', " ");
        let short = format!("{name}  {meters:.1}m");
        let width = render::text_width(&short) + 12.0;
        let (x, y) = layout.place(cfg.places[3], width, 16.0);
        c.card(x, y, width, 16.0);
        c.text(x + 6.0, y + 4.0, &short, ink);
    }

    if cfg.is_on(Module::Keystrokes) {
        keystrokes(&mut c, &mut layout, cfg);
    }

    let (cx, cy) = ((w / 2.0).floor(), (h / 2.0).floor());
    if cfg.is_on(Module::Crosshair) && m.menu.view == 0 {
        // После удара прицел расходится и плавно сжимается.
        let (s, g) = (cfg.size, cfg.gap + m.swing * m.swing * 4.0);
        if cfg.cross == "circle" || cfg.cross == "x" {
            if cfg.cross == "circle" {
                let at = |i: i32| {
                    let (sin, cos) = (i as f32 * std::f32::consts::TAU / 20.0).sin_cos();
                    (cx + 0.5 + cos * (s + g - 2.0), cy + 0.5 + sin * (s + g - 2.0))
                };
                for i in 0..20 {
                    effects::line(&mut c, at(i), at(i + 1), 1.0, 0xFFFF_FFFF);
                }
            } else {
                for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let from = (cx + dx * g, cy + dy * g);
                    let to = (cx + dx * (g + s), cy + dy * (g + s));
                    effects::line(&mut c, from, to, 1.0, 0xFFFF_FFFF);
                }
            }
        }
        let parts: Vec<[f32; 4]> = match cfg.cross.as_str() {
            "circle" | "x" => Vec::new(),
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

    if cfg.is_on(Module::Cooldown) {
        let (passed, total) = m.extra.swing_time;
        if total > 0.0 && passed < total {
            c.fill(cx - 8.0, cy + 10.0, 17.0, 2.0, 0x8080_8080);
            c.fill(cx - 8.0, cy + 10.0, 17.0 * (passed / total), 2.0, 0xFFFF_FFFF);
        }
        if m.extra.item_wait > 0.0 {
            c.text(cx + 12.0, cy - 4.0, &format!("{:.1}s", m.extra.item_wait), ink);
        }
    }
    if m.effects.crit_left > 0.0 {
        c.text(cx - render::text_width("CRIT!") / 2.0, cy - 24.0, "CRIT!", 0xFF_FFFF);
    }
    if cfg.is_on(Module::FoodWarn) && player.as_ref().is_some_and(|p| p.food <= [4, 6, 10, 14][cfg.opt(Module::FoodWarn, "below")]) {
        let text = "Low food!";
        let width = render::text_width(text) + 10.0;
        c.card(cx - width / 2.0, cy - 48.0, width, 14.0);
        c.text(cx - width / 2.0 + 5.0, cy - 44.0, text, ink);
    }
    if m.toast.1 > 0.0 {
        let width = render::text_width(&m.toast.0) + 12.0;
        let slide = (m.toast.1 * 4.0).min(1.0);
        let (x, y) = (w - (width + 4.0) * slide, h - 58.0);
        c.card(x, y, width, 16.0);
        c.text(x + 6.0, y + 4.0, &m.toast.0, ink);
    }

    // Мало здоровья: рамка по краям.
    if cfg.is_on(Module::LowHealth)
        && player.as_ref().is_some_and(|p| p.health > 0.0 && p.health <= [4.0, 6.0, 8.0, 10.0][cfg.opt(Module::LowHealth, "below")])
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

/// Эффекты на весь экран, под остальным HUD.
fn screen(c: &mut Canvas, m: &RootVisuals, w: f32, h: f32) {
    let on = |md| m.cfg.is_on(md);
    // Подкраска вместо смены времени: ничего в мире не меняет.
    if on(Module::TimeChanger) && m.cfg.opt(Module::TimeChanger, "mode") == 1 {
        let tint = [0x20FF_D9A0, 0x0000_0000, 0x40FF_7A20, 0x6010_1850, 0x9005_0A30]
            [m.cfg.opt(Module::TimeChanger, "time")];
        c.fill(0.0, 0.0, w, h, tint);
    }
    let power = |md| [0.6, 1.0, 1.7][m.cfg.opt(md, "power")];
    if on(Module::Dim) {
        let alpha = (48.0 * power(Module::Dim)) as u32;
        c.fill(0.0, 0.0, w, h, alpha << 24);
    }
    let edges = |c: &mut Canvas, from: f32, size: f32, color: u32| {
        c.fill(from, from, w - from * 2.0, size, color);
        c.fill(from, h - from - size, w - from * 2.0, size, color);
        c.fill(from, from + size, size, h - (from + size) * 2.0, color);
        c.fill(w - from - size, from + size, size, h - (from + size) * 2.0, color);
    };
    if on(Module::Vignette) {
        for i in 0..6u32 {
            edges(c, i as f32 * 5.0, 5.0, (((0x60 - i * 0x10) as f32 * power(Module::Vignette)) as u32) << 24);
        }
    }
    if on(Module::Glow) {
        let pulse = 0.5 + 0.5 * (m.session * [1.2, 2.5, 5.0][m.cfg.opt(Module::Glow, "speed")]).sin();
        for i in 0..4u32 {
            let alpha = ((0x50 - i * 0x14) as f32 * pulse * power(Module::Glow)) as u32;
            edges(c, i as f32 * 2.0, 2.0, alpha << 24 | 0x00FF_FFFF);
        }
    }
    if on(Module::Scope) && m.zooming {
        let side = (w - h) / 2.0;
        if side > 0.0 {
            c.fill(0.0, 0.0, side, h, 0xE000_0000);
            c.fill(w - side, 0.0, side, h, 0xE000_0000);
        }
        c.fill(side.max(0.0), h / 2.0, w - side.max(0.0) * 2.0, 1.0, 0x80FF_FFFF);
        c.fill(w / 2.0, 0.0, 1.0, h, 0x80FF_FFFF);
    }
    if on(Module::Hotbar) {
        // Полоска бежит над хотбаром.
        let x = w / 2.0 - 91.0;
        let t = (m.session * 0.6).fract() * 142.0;
        c.fill(x, h - 24.0, 182.0, 1.0, 0x60FF_FFFF);
        c.fill(x + t, h - 24.0, 40.0, 2.0, 0xFFFF_FFFF);
    }
}
