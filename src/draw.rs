//! Всё, что рисуется на экране.
use crate::{
    RootVisuals,
    config::{Config, ELEMENTS, Module},
    effects::{self, Camera, EYE},
    features, menu, options, visuals, waypoints,
};
use horizon_mod_sdk::{
    game, input,
    render::{self, FillShape, ItemShape, Point, Rect, Shape, TextShape},
};

pub struct Canvas {
    pub out: Vec<Shape>,
    pub back: u32,
    pub ink: u32,
    pub accent: u32,
    light: bool,
}

impl Canvas {
    fn new(cfg: &Config, time: f32, colors: Option<[u32; 3]>) -> Canvas {
        let a = ([30, 50, 70, 85, 100][cfg.global("alpha")] * 255 / 100) << 24;
        let (name, back, accent, ink) = cfg.theme();
        // Смена темы перетекает.
        let [back, accent, ink] = colors.unwrap_or([back, accent, ink]);
        Canvas {
            out: Vec::new(),
            back: a | back,
            ink,
            accent: if name == "Rainbow" { options::rainbow(time) } else { accent },
            light: (back >> 16 & 255) > 128,
        }
    }
    /// Делает фигуры с `from` прозрачнее в `a` раз и сдвигает.
    pub fn fade(&mut self, from: usize, a: f32, dx: f32, dy: f32) {
        if a >= 0.999 && dx == 0.0 && dy == 0.0 {
            return;
        }
        let dim = |color: u32, text: bool| {
            let mut alpha = color >> 24;
            // Текст без альфы игра рисует непрозрачным.
            if text && alpha == 0 {
                alpha = 255;
            }
            let alpha = (alpha as f32 * a.clamp(0.0, 1.0)) as u32;
            color & 0x00FF_FFFF | if text { alpha.max(8) } else { alpha } << 24
        };
        let shift = |p: &mut Point| {
            p.x += dx;
            p.y += dy;
        };
        for shape in &mut self.out[from..] {
            match shape {
                Shape::Fill(f) => {
                    f.rect.x += dx;
                    f.rect.y += dy;
                    f.color = dim(f.color, false);
                }
                Shape::Text(t) => {
                    shift(&mut t.at);
                    t.color = dim(t.color, true);
                }
                Shape::Item(i) => shift(&mut i.at),
                Shape::Quad(q) => {
                    shift(&mut q.corners.0);
                    shift(&mut q.corners.1);
                    shift(&mut q.corners.2);
                    shift(&mut q.corners.3);
                    q.color = dim(q.color, false);
                }
                _ => {}
            }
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
            shadow: !self.light && color & 0xFF_FFFF == 0xFF_FFFF,
        }));
    }
    /// Плашка с линией сверху.
    pub fn card(&mut self, x: f32, y: f32, w: f32, h: f32) {
        let back = self.back;
        menu::rounded(self, x, y, w, h, back);
        let accent = self.accent;
        self.fill(x + 3.0, y, w - 6.0, 1.0, 0xFF00_0000 | accent);
        self.fill(x + w / 4.0, y + 1.0, w / 2.0, 1.0, 0x6000_0000 | accent);
    }
}

#[derive(Clone, Copy)]
enum Anchor {
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    Center,
}

/// Раздаёт места в углах так, чтобы блоки не налезали друг на друга.
/// Блоки, перетащенные в HUD Editor, стоят где поставлены.
struct Layout {
    w: f32,
    h: f32,
    used: [f32; 5],
    moved: [Option<(f32, f32)>; ELEMENTS.len()],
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

    fn element(&mut self, name: &str, anchor: Anchor, w: f32, h: f32) -> (f32, f32) {
        match ELEMENTS.iter().position(|e| *e == name).and_then(|i| self.moved[i]) {
            Some((fx, fy)) => (fx * (self.w - w), fy * (self.h - h)),
            None => self.place(anchor, w, h),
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
    let mut shown = m.cfg.clone();
    shown.levels = m.anim.levels();
    if !m.menu.open {
        shown.reveal(m.hidden());
    }
    let cfg = &shown;
    let mut c = Canvas::new(cfg, m.session, m.anim.colors);
    let (w, h) = render::gui_size();
    let mut layout = Layout { w, h, used: [0.0; 5], moved: cfg.hud };
    let player = game::get_player();
    let ink = c.ink;
    let solid = 0xFF00_0000 | c.accent;

    if m.menu.open {
        let mark = c.out.len();
        m.menu.draw(&mut c, cfg, w, h);
        let a = m.menu.shown();
        c.fade(mark, a, 0.0, (1.0 - a) * 24.0);
        // Игра принимает не больше 1024 фигур; курсор (две последние) оставляем.
        if c.out.len() > 1024 {
            let cursor = c.out.split_off(c.out.len() - 2);
            c.out.truncate(1022);
            c.out.extend(cursor);
        }
        return c.out;
    }

    let zoom = if m.zooming { cfg.zoom() } else { 1.0 };
    let base = (cfg.fov() * m.fov_mod).min(140.0);
    let fov = 2.0 * ((base.to_radians() / 2.0).tan() / zoom).atan().to_degrees();
    let camera = player.as_ref().map(|p| {
        let eye = [m.feet[0], m.feet[1] + m.eye, m.feet[2]];
        let far = |x: f64, y: f64, z: f64| {
            ((x - eye[0]).powi(2) + (y - eye[1]).powi(2) + (z - eye[2]).powi(2)).sqrt()
        };
        let wall = match m.menu.view {
            2 => game::raycast(4.0).map(|hit| far(hit.x, hit.y, hit.z)),
            // Сзади луч пустить нельзя: берём увиденные блоки.
            1 => {
                let (sy, cy) = f64::from(p.yaw).to_radians().sin_cos();
                let (sp, cp) = f64::from(p.pitch).to_radians().sin_cos();
                let back = [eye[0] + sy * cp * 4.0, eye[1] + sp * 4.0, eye[2] - cy * cp * 4.0];
                m.blocks.hit(eye, back).map(|(at, ..)| far(at[0], at[1], at[2]))
            }
            _ => None,
        };
        Camera::view(m.menu.view, eye, p.yaw, p.pitch, wall, fov, w, h)
    });
    screen(&mut c, m, cfg, w, h);
    visuals::screen(&mut c, cfg, m.speed, m.session, w, h);
    m.extra.overlay(&mut c, |md| cfg.is_on(md), cfg.opt(Module::Cinema, "height"), w, h);
    m.effects.draw(&mut c, cfg, camera.as_ref(), w, h);
    let mark = c.out.len();
    if cfg.is_on(Module::SpeedLines) {
        let count = [14, 28, 48][cfg.opt(Module::SpeedLines, "count")];
        effects::speed_lines(&mut c, count, m.speed, m.session, w, h);
    }
    let a = cfg.level(Module::SpeedLines);
    c.fade(mark, a, 0.0, 0.0);

    if let (Some(p), Some(camera)) = (&player, &camera) {
        let at = m.feet;
        let eye = [at[0], at[1] + m.eye, at[2]];
        let time = m.session;
        let mark = c.out.len();
        if cfg.is_on(Module::Waypoint) {
            let beam = cfg.opt(Module::Waypoint, "beam") == 1;
            waypoints::draw(&mut c, camera, &m.waypoints, at, &p.dimension, beam, time);
        }
        c.fade(mark, cfg.level(Module::Waypoint), 0.0, 0.0);
        let mark = c.out.len();
        if cfg.is_on(Module::DeathPoint)
            && let Some(death) = m.extra.death
        {
            m.extra.marker(&mut c, camera, death, at, "Death");
        }
        c.fade(mark, cfg.level(Module::DeathPoint), 0.0, 0.0);
        let mark = c.out.len();
        if cfg.is_on(Module::Compass) {
            m.extra.compass(&mut c, p.yaw, w);
        }
        c.fade(mark, cfg.level(Module::Compass), 0.0, 0.0);
        let mark = c.out.len();
        if cfg.is_on(Module::Tracers) {
            let marks = m
                .waypoints
                .list
                .iter()
                .filter(|wp| wp.dimension == p.dimension)
                .map(|wp| (waypoints::centre(wp.block), options::rgb(wp.color, c.accent, time)))
                .chain(m.extra.death.map(|d| ([d[0], d[1] + 1.0, d[2]], 0xFF_FFFF)))
                .collect::<Vec<_>>();
            for (point, rgb) in marks {
                if let Some(to) = camera.project(point) {
                    effects::line(&mut c, (w / 2.0, h - 40.0), to, 1.0, 0x9000_0000 | rgb);
                }
            }
        }
        c.fade(mark, cfg.level(Module::Tracers), 0.0, 0.0);
        let mark = c.out.len();
        if cfg.is_on(Module::Orbit) {
            effects::orbit(&mut c, cfg, camera, at, time);
        }
        c.fade(mark, cfg.level(Module::Orbit), 0.0, 0.0);
        features::cosmetics(&mut c, cfg, camera, at, m.eye, p.yaw, m.menu.view != 0, time);
        features::boxes(&mut c, cfg, camera, at, &m.ghosts, m.menu.view != 0, time);
        let aim = cfg
            .is_on(Module::AimPoint)
            .then(|| game::raycast(64.0))
            .flatten()
            .map(|hit| [hit.x, hit.y, hit.z]);
        features::ground(&mut c, cfg, camera, at, p.yaw, aim, &m.crumbs, time);
        features::weather(&mut c, cfg, camera, at, time);
        features::magic(&mut c, cfg, camera, at, time);
        visuals::body(&mut c, cfg, camera, at, m.eye, p.yaw, m.menu.view != 0, m.speed, time);
        visuals::world(&mut c, cfg, camera, at, time);
        if cfg.is_on(Module::Confetti)
            && let Some((from, age)) = m.confetti
        {
            features::confetti(&mut c, camera, from, age);
        }
        if cfg.is_on(Module::Strike)
            && let Some((from, age)) = m.strike
        {
            let rgb = options::rgb(cfg.opt(Module::Strike, "color"), c.accent, time);
            features::strike(&mut c, camera, from, age, rgb);
        }
        let mark = c.out.len();
        if cfg.is_on(Module::Fireflies) {
            features::fireflies(&mut c, cfg, camera, at, time);
        }
        c.fade(mark, cfg.level(Module::Fireflies), 0.0, 0.0);
        let mark = c.out.len();
        if cfg.is_on(Module::ChunkBorder) {
            let tall = [6.0, 12.0, 32.0][cfg.opt(Module::ChunkBorder, "height")];
            let rgb = options::rgb(cfg.opt(Module::ChunkBorder, "color"), c.accent, time);
            effects::chunk_border(&mut c, camera, at, tall, rgb);
        }
        c.fade(mark, cfg.level(Module::ChunkBorder), 0.0, 0.0);
        let mark = c.out.len();
        if cfg.is_on(Module::WorldParticles) {
            effects::world_particles(&mut c, cfg, camera, at, time);
        }
        c.fade(mark, cfg.level(Module::WorldParticles), 0.0, 0.0);
        let mark = c.out.len();
        if cfg.is_on(Module::BlockOverlay)
            && let Some(hit) = game::raycast(5.0)
        {
            let width = [1.0, 2.0, 3.0][cfg.opt(Module::BlockOverlay, "width")];
            let rgb = options::rgb(cfg.opt(Module::BlockOverlay, "color"), c.accent, time);
            let block = [hit.block_x, hit.block_y, hit.block_z];
            if cfg.opt(Module::BlockOverlay, "fill") == 1 {
                effects::block_faces(&mut c, camera, block, 0x4000_0000 | rgb);
            }
            effects::block_box(&mut c, camera, block, width, 0xFF00_0000 | rgb);
        }
        c.fade(mark, cfg.level(Module::BlockOverlay), 0.0, 0.0);
        let mark = c.out.len();
        if cfg.is_on(Module::Trajectory)
            && let Some(item) = input::held()
        {
            let hit = game::raycast(128.0);
            let throw = effects::Throw {
                eye,
                yaw: p.yaw,
                pitch: p.pitch,
                // На земле вертикальная скорость бросок не получает.
                velocity: [m.velocity[0], if m.grounded { 0.0 } else { m.velocity[1] }, m.velocity[2]],
                // Если смотришь вниз или на уступ — считаем до его высоты.
                power: m.bow_power(),
                blocks: &m.blocks,
                ground: hit.as_ref().map_or(at[1], |hit| {
                    if hit.y < eye[1] - 0.5 { hit.y } else { at[1] }
                }),
            };
            let rgb = options::rgb(cfg.opt(Module::Trajectory, "color"), c.accent, time);
            effects::trajectory(&mut c, camera, &throw, &item.id, rgb);
        }
        c.fade(mark, cfg.level(Module::Trajectory), 0.0, 0.0);
    }
    features::sky(&mut c, cfg, m.session, w, h);
    features::frames(&mut c, cfg, m.speed, m.session, w, h);
    let mark = c.out.len();
    if cfg.is_on(Module::Stars) {
        let count = [20, 40, 80][cfg.opt(Module::Stars, "count")];
        features::stars(&mut c, count, m.session, w, h);
    }
    let a = cfg.level(Module::Stars);
    c.fade(mark, a, 0.0, 0.0);

    // Текстовый блок: вотермарка и информация.
    let mut lines = Vec::new();
    if cfg.is_on(Module::Watermark) {
        lines.push((Module::Watermark, cfg.name.clone()));
    }
    if cfg.is_on(Module::Fps) {
        lines.push((Module::Fps, format!("{} FPS", render::frame_stats().fps)));
    }
    if let Some(p) = &player {
        if cfg.is_on(Module::Coords) && !cfg.is_on(Module::Streamer) {
            lines.push((Module::Coords, format!("XYZ {} {} {}", p.x.floor(), p.y.floor(), p.z.floor())));
        }
        if cfg.is_on(Module::Angles) {
            let yaw = (p.yaw + 180.0).rem_euclid(360.0) - 180.0;
            lines.push((Module::Angles, format!("Yaw {yaw:.1}  Pitch {:.1}", p.pitch)));
        }
        if cfg.is_on(Module::Direction) {
            lines.push((Module::Direction, facing(p.yaw).to_string()));
        }
        if cfg.is_on(Module::Speed) {
            lines.push((Module::Speed, format!("{:.1} b/s", m.speed)));
        }
    }
    if let Some(p) = &player {
        if cfg.is_on(Module::Chunk) && !cfg.is_on(Module::Streamer) {
            lines.push((Module::Chunk, format!(
                "Chunk {} {}",
                (p.x / 16.0).floor(),
                (p.z / 16.0).floor()
            )));
        }
        if cfg.is_on(Module::Nether) && !cfg.is_on(Module::Streamer) {
            let (name, k) = if p.dimension.ends_with("the_nether") {
                ("Overworld", 8.0)
            } else {
                ("Nether", 0.125)
            };
            lines.push((Module::Nether, format!("{name} {} {}", (p.x * k).floor(), (p.z * k).floor())));
        }
    }
    if cfg.is_on(Module::Day)
        && let Some(t) = game::get_clock()
    {
        lines.push((Module::Day, format!("Day {}", t.day_time / 24000 + 1)));
    }
    if cfg.is_on(Module::Stats) {
        lines.push((Module::Stats, format!(
            "Jumps {}  Deaths {}  {:.0}m",
            m.extra.jumps, m.extra.deaths, m.extra.distance
        )));
    }
    if cfg.is_on(Module::Combo) && m.extra.combo > 0 {
        lines.push((Module::Combo, format!("Crit x{}", m.extra.combo)));
    }
    let hms = |s: f32| {
        let s = s as u64;
        format!("{}:{:02}:{:02}", s / 3600, s / 60 % 60, s % 60)
    };
    if cfg.is_on(Module::SessionTimer) {
        lines.push((Module::SessionTimer, format!("Session {}", hms(m.session))));
    }
    if cfg.is_on(Module::Stopwatch) {
        lines.push((Module::Stopwatch, format!("Stopwatch {}.{}", hms(m.stopwatch), (m.stopwatch * 10.0) as u64 % 10)));
    }
    if cfg.is_on(Module::Cps) {
        let (l, r) = input::clicks_per_second();
        lines.push((Module::Cps, format!("CPS {l} | {r}")));
    }
    if cfg.is_on(Module::MoveState) && player.is_some() {
        let held = |name: &str| input::mapping(name).is_some_and(|m| m.down);
        let state = if !m.grounded && m.velocity[1] < -0.05 {
            "Falling"
        } else if !m.grounded {
            "In air"
        } else if held("key.sneak") {
            "Sneaking"
        } else if m.speed > 4.8 {
            "Sprinting"
        } else if m.speed > 0.1 {
            "Walking"
        } else {
            "Standing"
        };
        lines.push((Module::MoveState, state.into()));
    }
    if cfg.is_on(Module::FallDistance) && m.fall > 0.5 {
        lines.push((Module::FallDistance, format!("Fall {:.1}", m.fall)));
    }
    if cfg.is_on(Module::Reach)
        && let Some(p) = &player
        && let Some(hit) = game::raycast(128.0)
    {
        let d = ((hit.x - p.x).powi(2) + (hit.y - p.y - EYE).powi(2) + (hit.z - p.z).powi(2)).sqrt();
        lines.push((Module::Reach, format!("Look {d:.1}m")));
    }
    if cfg.is_on(Module::NightTimer)
        && let Some(t) = game::get_clock()
    {
        // Ночь с 13000 до 23000 тиков.
        let now = t.day_time % 24000;
        let (name, left) = if (13000..23000).contains(&now) {
            ("Day", 23000 - now)
        } else {
            ("Night", (13000 + 24000 - now) % 24000)
        };
        let s = left / 20;
        lines.push((Module::NightTimer, format!("{name} in {}:{:02}", s / 60, s % 60)));
    }
    if cfg.is_on(Module::Trip) {
        lines.push((Module::Trip, format!("Trip {:.0}m", m.trip)));
    }
    if cfg.is_on(Module::OreHelper)
        && let Some(p) = &player
        && p.dimension.ends_with("overworld")
    {
        // Где руда встречается чаще всего.
        let ores = match p.y.floor() as i32 {
            ..=-33 => "Diamond, Redstone",
            -32..=-1 => "Gold, Lapis",
            0..=31 => "Lapis, Iron",
            32..=63 => "Copper",
            64..=127 => "Coal",
            _ => "Iron, Emerald",
        };
        lines.push((Module::OreHelper, format!("Y {}: {ores}", p.y.floor())));
    }
    if cfg.is_on(Module::MaxSpeed) {
        lines.push((Module::MaxSpeed, format!("Max {:.1} b/s", m.max_speed)));
    }
    if cfg.is_on(Module::Time) {
        let s = m.session as u64;
        let world = game::get_clock().map_or_else(String::new, |t| format!("{}  ", clock(t.day_time)));
        lines.push((Module::Time, format!("{world}{}:{:02}", s / 60, s % 60)));
    }
    let wide = lines.iter().map(|l| render::text_width(&l.1) + 10.0).fold(0.0, f32::max);
    let tall = lines.len() as f32 * 13.0;
    let moved = cfg.hud[0].map(|(fx, fy)| (fx * (w - wide), fy * (h - tall)));
    for (row, (module, line)) in lines.into_iter().enumerate() {
        let width = render::text_width(&line) + 10.0;
        let (x, y) = match moved {
            Some((x, y)) => (x, y + row as f32 * 13.0),
            None => layout.place(Anchor::TopLeft, width, 13.0),
        };
        let mark = c.out.len();
        c.fill(x, y, width, 13.0, c.back);
        c.fill(x, y, 2.0, 13.0, solid);
        c.text(x + 6.0, y + 3.0, &line, ink);
        let a = cfg.level(module);
        c.fade(mark, a, (a - 1.0) * 30.0, 0.0);
    }

    // Status HUD: здоровье и голод в стиле target hud.
    let mark = c.out.len();
    if cfg.is_on(Module::Status)
        && let Some(p) = &player
    {
        let (x, y) = layout.element("status", Anchor::BottomLeft, 110.0, 32.0);
        c.card(x, y, 110.0, 32.0);
        c.text(x + 5.0, y + 5.0, &format!("HP {:.1}", m.anim.health), ink);
        let food = format!("Food {}", p.food);
        c.text(x + 105.0 - render::text_width(&food), y + 5.0, &food, ink);
        for (row, part) in [m.anim.health / 20.0, m.anim.food / 20.0].into_iter().enumerate() {
            let bar_y = y + 18.0 + row as f32 * 7.0;
            c.fill(x + 5.0, bar_y, 100.0, 4.0, 0x8080_8080);
            c.fill(x + 5.0, bar_y, 100.0 * part.clamp(0.0, 1.0), 4.0, solid);
        }
    }
    let a = cfg.level(Module::Status);
    c.fade(mark, a, (a - 1.0) * 30.0, 0.0);

    // Предмет в руке.
    let mark = c.out.len();
    if cfg.is_on(Module::Item)
        && let Some(item) = input::held()
    {
        let short = item.id.rsplit(':').next().unwrap_or("").replace('_', " ");
        let label = format!("{short} x{}", item.count);
        let width = render::text_width(&label) + 28.0;
        let (x, y) = layout.element("item", Anchor::BottomRight, width, 20.0);
        c.card(x, y, width, 20.0);
        c.out.push(Shape::Item(ItemShape {
            item: item.id,
            at: Point { x: x + 3.0, y: y + 2.0 },
            scale: 1.0,
        }));
        c.text(x + 23.0, y + 6.0, &label, ink);
    }
    let a = cfg.level(Module::Item);
    c.fade(mark, a, (1.0 - a) * 30.0, 0.0);

    // Блок, на который смотришь.
    let mark = c.out.len();
    if cfg.is_on(Module::Block)
        && let Some(hit) = game::raycast(5.0)
    {
        let meters = player.as_ref().map_or(0.0, |p| {
            ((hit.x - p.x).powi(2) + (hit.y - p.y - EYE).powi(2) + (hit.z - p.z).powi(2)).sqrt()
        });
        let name = hit.block.rsplit(':').next().unwrap_or("").replace('_', " ");
        let short = format!("{name}  {meters:.1}m");
        let width = render::text_width(&short) + 12.0;
        let (x, y) = layout.element("block", Anchor::Center, width, 16.0);
        c.card(x, y, width, 16.0);
        c.text(x + 6.0, y + 4.0, &short, ink);
    }
    let a = cfg.level(Module::Block);
    c.fade(mark, a, 0.0, (1.0 - a) * 12.0);

    let mark = c.out.len();
    if cfg.is_on(Module::Keystrokes) {
        keystrokes(&mut c, &mut layout, &m.anim.keys);
    }
    let a = cfg.level(Module::Keystrokes);
    c.fade(mark, a, (a - 1.0) * 30.0, 0.0);

    let (cx, cy) = ((w / 2.0).floor(), (h / 2.0).floor());
    let mark = c.out.len();
    if cfg.is_on(Module::Crosshair) && m.menu.view == 0 {
        // После удара прицел расходится и плавно сжимается.
        let s = [2.0, 3.0, 4.0, 6.0, 8.0, 10.0][cfg.opt(Module::Crosshair, "size")];
        let g = [0.0, 2.0, 3.0, 5.0, 8.0][cfg.opt(Module::Crosshair, "gap")] + m.swing * m.swing * 4.0;
        let tone = 0xFF00_0000 | options::rgb(cfg.opt(Module::Crosshair, "color"), c.accent, m.session);
        let style = ["plus", "dot", "square", "circle", "x"][cfg.opt(Module::Crosshair, "style")];
        if style == "circle" || style == "x" {
            if style == "circle" {
                let at = |i: i32| {
                    let (sin, cos) = (i as f32 * std::f32::consts::TAU / 20.0).sin_cos();
                    (cx + 0.5 + cos * (s + g - 2.0), cy + 0.5 + sin * (s + g - 2.0))
                };
                for i in 0..20 {
                    effects::line(&mut c, at(i), at(i + 1), 1.0, tone);
                }
            } else {
                for (dx, dy) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                    let from = (cx + dx * g, cy + dy * g);
                    let to = (cx + dx * (g + s), cy + dy * (g + s));
                    effects::line(&mut c, from, to, 1.0, tone);
                }
            }
        }
        let parts: Vec<[f32; 4]> = match style {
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
            c.fill(cx + x, cy + y, rw, rh, tone);
        }
    }
    let a = cfg.level(Module::Crosshair);
    c.fade(mark, a, 0.0, 0.0);
    if m.click_flash > 0.0 {
        for i in 4..8 {
            let i = i as f32;
            for (dx, dy) in [(-i, -i), (i, -i), (-i, i), (i, i)] {
                c.fill(cx + dx, cy + dy, 1.0, 1.0, 0xFFFF_FFFF);
            }
        }
    }

    let mark = c.out.len();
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
    let a = cfg.level(Module::Cooldown);
    c.fade(mark, a, 0.0, 0.0);
    if m.effects.crit_left > 0.0 {
        c.text(cx - render::text_width("CRIT!") / 2.0, cy - 24.0, "CRIT!", 0xFF_FFFF);
    }
    let mark = c.out.len();
    if cfg.is_on(Module::FoodWarn) && player.as_ref().is_some_and(|p| p.food <= [4, 6, 10, 14][cfg.opt(Module::FoodWarn, "below")]) {
        let text = "Low food!";
        let width = render::text_width(text) + 10.0;
        c.card(cx - width / 2.0, cy - 48.0, width, 14.0);
        c.text(cx - width / 2.0 + 5.0, cy - 44.0, text, ink);
    }
    let a = cfg.level(Module::FoodWarn);
    c.fade(mark, a, 0.0, (1.0 - a) * 12.0);
    if m.toast.1 > 0.0 {
        let width = render::text_width(&m.toast.0) + 12.0;
        let slide = (m.toast_age * 5.0).min(m.toast.1 * 4.0).clamp(0.0, 1.0);
        let slide = slide * slide * (3.0 - 2.0 * slide);
        let (x, y) = (w - (width + 4.0) * slide, h - 58.0);
        c.card(x, y, width, 16.0);
        c.text(x + 6.0, y + 4.0, &m.toast.0, ink);
    }

    let mark = c.out.len();
    if cfg.is_on(Module::BridgeHelper)
        && let Some(p) = &player
        && p.pitch > 45.0
    {
        // Удобный угол для моста спиной вперёд.
        let good = (75.0..=81.0).contains(&p.pitch);
        let count = input::held().map_or(0, |i| i.count);
        let text = format!("{:.1}°  x{count}", p.pitch);
        let color = if good { 0xFF50_E070 } else { 0xFFFF_9530 };
        c.text(cx + 12.0, cy + 8.0, &text, color);
    }
    let a = cfg.level(Module::BridgeHelper);
    c.fade(mark, a, 0.0, 0.0);
    if cfg.is_on(Module::VoidWarn)
        && player.as_ref().is_some_and(|p| {
            (p.dimension.ends_with("overworld") && p.y < -58.0) || (p.dimension.ends_with("the_end") && p.y < 40.0)
        })
        && (m.session * 4.0) as u32 % 2 == 0
    {
        c.text(cx - render::text_width("VOID!") / 2.0, cy - 60.0, "VOID!", 0xFFFF_4040);
    }
    let mark = c.out.len();
    if cfg.is_on(Module::HpText)
        && let Some(p) = &player
    {
        let text = format!("{:.1} HP", p.health);
        c.text(cx - render::text_width(&text) / 2.0, cy + 15.0, &text, 0xFF00_0000 | c.accent);
    }
    let a = cfg.level(Module::HpText);
    c.fade(mark, a, 0.0, (1.0 - a) * 12.0);
    let mark = c.out.len();
    if cfg.is_on(Module::ItemCount)
        && let Some(item) = input::held()
    {
        let text = format!("x{}", item.count);
        c.text(cx - render::text_width(&text) / 2.0, h - 52.0, &text, 0xFFFF_FFFF);
    }
    let a = cfg.level(Module::ItemCount);
    c.fade(mark, a, 0.0, (1.0 - a) * 12.0);
    let mark = c.out.len();
    if cfg.is_on(Module::Island) {
        let time = game::get_clock().map_or_else(String::new, |t| format!("  |  {}", clock(t.day_time)));
        let text = format!("{}  |  {} FPS{time}", cfg.name, render::frame_stats().fps);
        let width = render::text_width(&text) + 16.0;
        let y = if cfg.is_on(Module::Compass) { 23.0 } else { 4.0 };
        let back = c.back;
        menu::rounded(&mut c, (w - width) / 2.0, y, width, 15.0, back);
        c.fill(cx - width / 4.0, y + 13.0, width / 2.0, 1.0, 0xFF00_0000 | c.accent);
        c.text((w - width) / 2.0 + 8.0, y + 3.0, &text, ink);
    }
    let a = cfg.level(Module::Island);
    c.fade(mark, a, 0.0, (a - 1.0) * 12.0);
    let mark = c.out.len();
    if cfg.is_on(Module::WaypointArrow)
        && let Some(p) = &player
        && let Some(i) = m.waypoints.nearest(m.feet, &p.dimension)
    {
        let wp = &m.waypoints.list[i];
        let to = waypoints::centre(wp.block);
        let yaw = (-(to[0] - m.feet[0])).atan2(to[2] - m.feet[2]) as f32;
        let (sin, cos) = (yaw - p.yaw.to_radians()).sin_cos();
        let centre = (cx, 52.0);
        // Стрелка: вверх — прямо по курсу.
        let at = |x: f32, y: f32| (centre.0 + x * cos - y * sin, centre.1 + x * sin + y * cos);
        let rgb = 0xFF00_0000 | options::rgb(wp.color, c.accent, m.session);
        effects::line(&mut c, at(0.0, -9.0), at(6.0, 6.0), 2.0, rgb);
        effects::line(&mut c, at(0.0, -9.0), at(-6.0, 6.0), 2.0, rgb);
        effects::line(&mut c, at(-6.0, 6.0), at(0.0, 2.0), 2.0, rgb);
        effects::line(&mut c, at(6.0, 6.0), at(0.0, 2.0), 2.0, rgb);
    }
    let a = cfg.level(Module::WaypointArrow);
    c.fade(mark, a, 0.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::SpeedGraph) {
        let (x, y) = layout.element("speedgraph", Anchor::BottomRight, 90.0, 34.0);
        let label = format!("Speed {:.1}", m.speed);
        features::graph(&mut c, x, y, &m.speed_history, &label);
    }
    let a = cfg.level(Module::SpeedGraph);
    c.fade(mark, a, (1.0 - a) * 30.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::FpsGraph) {
        let (x, y) = layout.element("fpsgraph", Anchor::BottomRight, 90.0, 34.0);
        let label = format!("FPS {}", render::frame_stats().fps);
        features::graph(&mut c, x, y, &m.fps_history, &label);
    }
    let a = cfg.level(Module::FpsGraph);
    c.fade(mark, a, (1.0 - a) * 30.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::WaypointList) && !m.waypoints.list.is_empty() {
        let tall = m.waypoints.list.len() as f32 * 10.0 + 6.0;
        let (x, y) = layout.element("wplist", Anchor::TopLeft, 110.0, tall);
        c.card(x, y, 110.0, tall);
        for (i, wp) in m.waypoints.list.iter().enumerate() {
            let ry = y + 4.0 + i as f32 * 10.0;
            let rgb = 0xFF00_0000 | options::rgb(wp.color, c.accent, m.session);
            c.fill(x + 4.0, ry + 1.0, 6.0, 6.0, rgb);
            let [bx, by, bz] = wp.block;
            let text = if cfg.is_on(Module::Streamer) {
                format!("#{}", i + 1)
            } else {
                format!("{bx} {by} {bz}")
            };
            c.text(x + 13.0, ry, &text, ink);
        }
    }
    let a = cfg.level(Module::WaypointList);
    c.fade(mark, a, (a - 1.0) * 30.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::Heartbeat)
        && player.as_ref().is_some_and(|p| {
            p.health > 0.0 && p.health <= [4.0, 6.0, 8.0, 10.0][cfg.opt(Module::Heartbeat, "below")]
        })
    {
        // Два удара подряд и пауза.
        let t = (m.session * 1.2).fract();
        let beat = (1.0 - (t - 0.1).abs() * 8.0).max(0.0).max((1.0 - (t - 0.35).abs() * 8.0).max(0.0) * 0.7);
        for i in 0..5 {
            let k = i as f32 * 4.0;
            let color = 0x00FF_2030 | ((beat * (100.0 - i as f32 * 18.0)) as u32) << 24;
            c.fill(k, k, w - k * 2.0, 4.0, color);
            c.fill(k, h - k - 4.0, w - k * 2.0, 4.0, color);
            c.fill(k, k + 4.0, 4.0, h - k * 2.0 - 8.0, color);
            c.fill(w - k - 4.0, k + 4.0, 4.0, h - k * 2.0 - 8.0, color);
        }
    }
    let a = cfg.level(Module::Heartbeat);
    c.fade(mark, a, 0.0, 0.0);

    // Мало здоровья: рамка по краям.
    let mark = c.out.len();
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
    let a = cfg.level(Module::LowHealth);
    c.fade(mark, a, 0.0, 0.0);

    if cfg.is_on(Module::CpsGraph) {
        let mark = c.out.len();
        let (x, y) = layout.place(Anchor::BottomRight, 90.0, 34.0);
        let (l, _) = input::clicks_per_second();
        features::graph(&mut c, x, y, &m.cps_history, &format!("CPS {l}"));
        let a = cfg.level(Module::CpsGraph);
        c.fade(mark, a, (1.0 - a) * 30.0, 0.0);
    }
    if cfg.is_on(Module::Radar)
        && let Some(p) = &player
    {
        let mark = c.out.len();
        let (x, y) = layout.place(Anchor::BottomLeft, 56.0, 56.0);
        let (mx, my) = (x + 28.0, y + 28.0);
        let back = c.back;
        menu::rounded(&mut c, x, y, 56.0, 56.0, back);
        let grid = 0x4000_0000 | c.accent;
        c.fill(mx, y + 4.0, 1.0, 48.0, grid);
        c.fill(x + 4.0, my, 48.0, 1.0, grid);
        // Бегущий луч; верх — куда смотришь.
        let sweep = m.session * 2.5;
        let beam = 0x9000_0000 | c.accent;
        effects::line(&mut c, (mx, my), (mx + sweep.cos() * 24.0, my + sweep.sin() * 24.0), 1.0, beam);
        let (sin, cos) = p.yaw.to_radians().sin_cos();
        for wp in m.waypoints.list.iter().filter(|wp| wp.dimension == p.dimension) {
            let to = waypoints::centre(wp.block);
            let (dx, dz) = ((to[0] - m.feet[0]) as f32, (to[2] - m.feet[2]) as f32);
            let (mut side, mut ahead) = (-dx * cos - dz * sin, -dx * sin + dz * cos);
            // Дальние прижимаются к краю; край — 128 блоков.
            side *= 24.0 / 128.0;
            ahead *= 24.0 / 128.0;
            let k = (24.0 / side.hypot(ahead).max(0.01)).min(1.0);
            let rgb = 0xFF00_0000 | options::rgb(wp.color, c.accent, m.session);
            c.fill(mx + side * k - 1.5, my - ahead * k - 1.5, 3.0, 3.0, rgb);
        }
        c.fill(mx - 1.0, my - 1.0, 3.0, 3.0, 0xFFFF_FFFF);
        let a = cfg.level(Module::Radar);
        c.fade(mark, a, (a - 1.0) * 30.0, 0.0);
    }
    if cfg.is_on(Module::SlotPopup)
        && m.popup.1 > 0.0
    {
        let mark = c.out.len();
        let width = render::text_width(&m.popup.0) + 14.0;
        let y = h - 70.0;
        let back = c.back;
        menu::rounded(&mut c, cx - width / 2.0, y, width, 14.0, back);
        c.text(cx - width / 2.0 + 7.0, y + 3.0, &m.popup.0, ink);
        // Появляется снизу и тает.
        let a = ((1.5 - m.popup.1) * 6.0).min(m.popup.1 * 3.0).clamp(0.0, 1.0);
        c.fade(mark, a.min(cfg.level(Module::SlotPopup)), 0.0, (1.0 - a) * 8.0);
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
        let count = names.len() as f32;
        for (row, (name, tw)) in names.into_iter().enumerate() {
            let (x, y) = match cfg.hud[5] {
                Some((fx, fy)) => (
                    fx * (w - tw - 8.0),
                    fy * (h - (count * 11.0).min(h)) + row as f32 * 11.0,
                ),
                None => layout.place(Anchor::TopRight, tw + 8.0, 8.0),
            };
            if y > h - 14.0 {
                break;
            }
            let mark = c.out.len();
            c.fill(x, y, tw + 8.0, 11.0, c.back);
            // Полоска переливается сверху вниз.
            let glow = 0.65 + 0.35 * (m.session * 3.0 - row as f32 * 0.5).sin();
            let bar = ((glow * 255.0) as u32) << 24 | c.accent;
            c.fill(x + tw + 6.0, y, 2.0, 11.0, bar);
            c.text(x + 3.0, y + 2.0, name, ink);
            let a = Module::ALL.iter().find(|md| md.title() == name).map_or(1.0, |md| cfg.level(*md));
            let a = a.min(cfg.level(Module::ModuleList));
            c.fade(mark, a, (1.0 - a) * (tw + 8.0), 0.0);
        }
    }

    // Закрывающееся меню уезжает поверх HUD.
    let a = m.menu.shown();
    if a > 0.0 {
        let mark = c.out.len();
        m.menu.draw(&mut c, cfg, w, h);
        c.fade(mark, a, 0.0, (1.0 - a) * 24.0);
    }

    // Игра принимает не больше 1024 фигур.
    c.out.truncate(1024);
    c.out
}

fn keystrokes(c: &mut Canvas, layout: &mut Layout, glow: &[f32; 6]) {
    let (lmb, rmb) = input::clicks_per_second();
    let (ox, oy) = layout.element("keys", Anchor::BottomLeft, 64.0, 58.0);
    let keys = [
        (22.0, 0.0, 20.0, "W".to_string(), "key.forward"),
        (0.0, 22.0, 20.0, "A".to_string(), "key.left"),
        (22.0, 22.0, 20.0, "S".to_string(), "key.back"),
        (44.0, 22.0, 20.0, "D".to_string(), "key.right"),
        (0.0, 44.0, 31.0, format!("L {lmb}"), "key.attack"),
        (33.0, 44.0, 31.0, format!("R {rmb}"), "key.use"),
    ];
    for ((x, y, kw, label, _), glow) in keys.into_iter().zip(glow) {
        let kh = if y == 44.0 { 14.0 } else { 20.0 };
        c.fill(ox + x, oy + y, kw, kh, c.back);
        // Нажатие вспыхивает и плавно гаснет.
        let flash = ((glow * 220.0) as u32) << 24 | c.accent;
        c.fill(ox + x, oy + y, kw, kh, flash);
        let tw = render::text_width(&label);
        let color = if *glow > 0.5 { c.back & 0xFF_FFFF } else { c.ink };
        c.text(ox + x + ((kw - tw) / 2.0).floor(), oy + y + ((kh - 8.0) / 2.0).floor(), &label, color);
    }
}

/// Эффекты на весь экран, под остальным HUD.
fn screen(c: &mut Canvas, m: &RootVisuals, cfg: &Config, w: f32, h: f32) {
    let on = |md| cfg.is_on(md);
    // Подкраска вместо смены времени: ничего в мире не меняет.
    if on(Module::TimeChanger) && m.cfg.opt(Module::TimeChanger, "mode") == 1 {
        let tint = [0x20FF_D9A0, 0x0000_0000, 0x40FF_7A20, 0x6010_1850, 0x9005_0A30]
            [m.cfg.opt(Module::TimeChanger, "time")];
        c.fill(0.0, 0.0, w, h, tint);
    }
    let power = |md| [0.6, 1.0, 1.7][m.cfg.opt(md, "power")];
    let mark = c.out.len();
    if on(Module::Dim) {
        let alpha = (48.0 * power(Module::Dim)) as u32;
        c.fill(0.0, 0.0, w, h, alpha << 24);
    }
    c.fade(mark, cfg.level(Module::Dim), 0.0, 0.0);
    let edges = |c: &mut Canvas, from: f32, size: f32, color: u32| {
        c.fill(from, from, w - from * 2.0, size, color);
        c.fill(from, h - from - size, w - from * 2.0, size, color);
        c.fill(from, from + size, size, h - (from + size) * 2.0, color);
        c.fill(w - from - size, from + size, size, h - (from + size) * 2.0, color);
    };
    let mark = c.out.len();
    if on(Module::Vignette) {
        for i in 0..6u32 {
            edges(c, i as f32 * 5.0, 5.0, (((0x60 - i * 0x10) as f32 * power(Module::Vignette)) as u32) << 24);
        }
    }
    c.fade(mark, cfg.level(Module::Vignette), 0.0, 0.0);
    let mark = c.out.len();
    if on(Module::Glow) {
        let pulse = 0.5 + 0.5 * (m.session * [1.2, 2.5, 5.0][m.cfg.opt(Module::Glow, "speed")]).sin();
        for i in 0..4u32 {
            let alpha = ((0x50 - i * 0x14) as f32 * pulse * power(Module::Glow)) as u32;
            let color = alpha << 24 | c.accent;
            edges(c, i as f32 * 2.0, 2.0, color);
        }
    }
    c.fade(mark, cfg.level(Module::Glow), 0.0, 0.0);
    if on(Module::Scope) && m.zooming {
        let side = (w - h) / 2.0;
        if side > 0.0 {
            c.fill(0.0, 0.0, side, h, 0xE000_0000);
            c.fill(w - side, 0.0, side, h, 0xE000_0000);
        }
        c.fill(side.max(0.0), h / 2.0, w - side.max(0.0) * 2.0, 1.0, 0x80FF_FFFF);
        c.fill(w / 2.0, 0.0, 1.0, h, 0x80FF_FFFF);
    }
    let mark = c.out.len();
    if on(Module::Hotbar) {
        // Полоска бежит над хотбаром.
        let x = w / 2.0 - 91.0;
        let t = (m.session * 0.6).fract() * 142.0;
        c.fill(x, h - 24.0, 182.0, 1.0, 0x6000_0000 | c.accent);
        c.fill(x + t, h - 24.0, 40.0, 2.0, 0xFF00_0000 | c.accent);
    }
    c.fade(mark, cfg.level(Module::Hotbar), 0.0, 0.0);
}
