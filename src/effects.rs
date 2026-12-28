//! Эффекты: кольцо прыжка и след (3D-точки, спроецированные на HUD), частицы удара.
use crate::{
    blocks::Blocks,
    config::{Config, Module},
    draw::Canvas,
    options,
};
use horizon_mod_sdk::{
    render::{Point, QuadShape, Shape},
};

const RING_LIFE: f32 = 0.7;
const PARTICLE_LIFE: f32 = 0.35;
pub const EYE: f64 = 1.62;

#[derive(Default)]
pub struct Effects {
    /// (центр на земле, возраст, приземление ли это)
    rings: Vec<([f64; 3], f32, bool)>,
    trail: Vec<([f64; 3], f32)>,
    trail_life: f32,
    bursts: Vec<f32>,
    bubbles: Vec<f32>,
    /// (точка, поворот, возраст)
    steps: Vec<([f64; 3], f32, f32)>,
    left_foot: bool,
    /// Сколько ещё показывать надпись крита.
    pub crit_left: f32,
    clock: f32,
    /// Поставленные блоки: (блок, возраст).
    flashes: Vec<([i32; 3], f32)>,
    slashes: Vec<f32>,
    ripples: Vec<f32>,
    /// Осколки: (откуда, скорость, возраст).
    debris: Vec<([f64; 3], [f64; 3], f32)>,
}

impl Effects {
    pub fn jump(&mut self, at: [f64; 3], land: bool) {
        if self.rings.len() >= 3 {
            self.rings.remove(0);
        }
        self.rings.push((at, 0.0, land));
    }
    pub fn hit(&mut self) {
        if self.bursts.len() >= 4 {
            self.bursts.remove(0);
        }
        self.bursts.push(0.0);
    }
    pub fn bubble(&mut self) {
        if self.bubbles.len() >= 3 {
            self.bubbles.remove(0);
        }
        self.bubbles.push(0.0);
    }
    pub fn placed(&mut self, block: [i32; 3]) {
        if self.flashes.len() >= 4 {
            self.flashes.remove(0);
        }
        self.flashes.push((block, 0.0));
    }
    pub fn slash(&mut self) {
        self.slashes = vec![0.0];
    }
    pub fn ripple(&mut self) {
        if self.ripples.len() >= 3 {
            self.ripples.remove(0);
        }
        self.ripples.push(0.0);
    }
    pub fn broken(&mut self, block: [i32; 3]) {
        if self.debris.len() > 40 {
            self.debris.clear();
        }
        let mid = [0, 1, 2].map(|i| f64::from(block[i]) + 0.5);
        for i in 0..16 {
            let a = f64::from(i) * 2.399;
            let speed = 1.0 + f64::from(i % 4) * 0.5;
            let v = [a.cos() * speed, 1.0 + f64::from(i % 5) * 0.5, a.sin() * speed];
            self.debris.push((mid, v, 0.0));
        }
    }
    pub fn crit(&mut self) {
        self.crit_left = 0.5;
    }
    pub fn footprint(&mut self, at: [f64; 3], yaw: f32) {
        let far = self.steps.last().is_none_or(|(p, _, _)| {
            (p[0] - at[0]).hypot(p[2] - at[2]) > 0.7
        });
        if far {
            if self.steps.len() >= 16 {
                self.steps.remove(0);
            }
            self.left_foot = !self.left_foot;
            let side = if self.left_foot { 0.18 } else { -0.18 };
            let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
            self.steps.push(([at[0] + cos * side, at[1], at[2] + sin * side], yaw, 0.0));
        }
    }
    pub fn step_to(&mut self, at: [f64; 3], life: f32) {
        self.trail_life = life;
        let far = self.trail.last().is_none_or(|(p, _)| {
            (p[0] - at[0]).hypot(p[2] - at[2]) > 0.18 || (p[1] - at[1]).abs() > 0.12
        });
        if far {
            if self.trail.len() >= 80 {
                self.trail.remove(0);
            }
            self.trail.push((at, 0.0));
        }
    }
    pub fn age(&mut self, seconds: f32) {
        self.clock += seconds;
        for (_, age) in &mut self.flashes {
            *age += seconds;
        }
        self.flashes.retain(|f| f.1 < 0.6);
        for age in &mut self.slashes {
            *age += seconds;
        }
        self.slashes.retain(|s| *s < 0.22);
        for age in &mut self.ripples {
            *age += seconds;
        }
        self.ripples.retain(|s| *s < 0.45);
        for piece in &mut self.debris {
            piece.2 += seconds;
        }
        self.debris.retain(|d| d.2 < 0.8);
        for ring in &mut self.rings {
            ring.1 += seconds;
        }
        for (_, age) in &mut self.trail {
            *age += seconds;
        }
        for age in &mut self.bursts {
            *age += seconds;
        }
        for age in &mut self.bubbles {
            *age += seconds;
        }
        for step in &mut self.steps {
            step.2 += seconds;
        }
        self.steps.retain(|s| s.2 < 4.0);
        self.bubbles.retain(|b| *b < PARTICLE_LIFE);
        self.crit_left = (self.crit_left - seconds).max(0.0);
        self.rings.retain(|r| r.1 < RING_LIFE);
        let life = self.trail_life;
        self.trail.retain(|t| t.1 < life);
        self.bursts.retain(|b| *b < PARTICLE_LIFE);
    }

    pub fn draw(
        &self,
        c: &mut Canvas,
        cfg: &Config,
        camera: Option<&Camera>,
        w: f32,
        h: f32,
    ) {
        let enabled = |m| cfg.is_on(m);
        let accent = c.accent;
        let time = self.clock;
        let color_of = |m| options::rgb(cfg.opt(m, "color"), accent, time);
        if enabled(Module::Particles) {
            for age in &self.bursts {
                let t = age / PARTICLE_LIFE;
                let color = color_of(Module::Particles) | (((1.0 - t) * 255.0) as u32) << 24;
                let count = [6, 10, 16, 24][cfg.opt(Module::Particles, "count")];
                for i in 0..count {
                    let angle = i as f32 * std::f32::consts::TAU / count as f32 + 0.3;
                    let radius = 6.0 + t * (18.0 + (i % 3) as f32 * 7.0);
                    let (sin, cos) = angle.sin_cos();
                    c.fill(w / 2.0 + cos * radius, h / 2.0 + sin * radius, 2.0, 2.0, color);
                }
            }
        }
        for age in &self.bubbles {
            let t = age / PARTICLE_LIFE;
            let color = color_of(Module::HitBubble) | (((1.0 - t) * 220.0) as u32) << 24;
            let radius = 4.0 + t * [10.0, 18.0, 32.0][cfg.opt(Module::HitBubble, "size")];
            let at = |i: i32| {
                let (sin, cos) = (i as f32 * std::f32::consts::TAU / 24.0).sin_cos();
                (w / 2.0 + cos * radius, h / 2.0 + sin * radius)
            };
            for i in 0..24 {
                line(c, at(i), at(i + 1), 1.0, color);
            }
        }
        if enabled(Module::SwordSlash) {
            for age in &self.slashes {
                let t = age / 0.22;
                let rgb = color_of(Module::SwordSlash);
                let at = |i: i32, r: f32| {
                    let angle = -1.1 + i as f32 * 0.14;
                    let (sin, cos) = angle.sin_cos();
                    (w / 2.0 - 20.0 + cos * r, h / 2.0 + 10.0 + sin * r)
                };
                // Дуга проносится сверху вниз и тает.
                let head = (t * 16.0) as i32;
                for i in (head - 8).max(0)..head.min(14) {
                    let alpha = (255 - (head - i) * 28).max(30) as u32;
                    let color = rgb | ((alpha as f32 * (1.0 - t * 0.5)) as u32) << 24;
                    let width = (8 - (head - i)).max(1) as f32;
                    line(c, at(i, 70.0), at(i + 1, 70.0), width, color);
                }
            }
        }
        if enabled(Module::ClickRipple) {
            for age in &self.ripples {
                let t = age / 0.45;
                let rgb = color_of(Module::ClickRipple) | (((1.0 - t) * 220.0) as u32) << 24;
                let r = 3.0 + t * 26.0;
                let at = |i: i32| {
                    let (sin, cos) = (i as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                    (w / 2.0 + cos * r, h / 2.0 + sin * r * 0.45 + 8.0)
                };
                for i in 0..16 {
                    line(c, at(i), at(i + 1), 2.0, rgb);
                }
            }
        }
        let Some(camera) = camera else { return };
        if enabled(Module::Footprints) {
            for (at, yaw, age) in &self.steps {
                let color = color_of(Module::Footprints) | (((1.0 - age / 4.0) * 190.0) as u32) << 24;
                let (sin, cos) = f64::from(*yaw).to_radians().sin_cos();
                let toe = [at[0] - sin * 0.14, at[1] + 0.02, at[2] + cos * 0.14];
                let heel = [at[0] + sin * 0.14, at[1] + 0.02, at[2] - cos * 0.14];
                if let (Some(a), Some(b)) = (camera.project(toe), camera.project(heel)) {
                    line(c, a, b, 3.0, color);
                }
            }
        }
        if enabled(Module::JumpCircle) || enabled(Module::LandCircle) {
            for (centre, age, land) in &self.rings {
                let t = age / RING_LIFE;
                let kind = if *land { Module::LandCircle } else { Module::JumpCircle };
                let radius = 0.4 + f64::from(t) * [0.8, 1.4, 2.4][cfg.opt(kind, "size")];
                let color = color_of(kind) | (((1.0 - t) * 255.0) as u32) << 24;
                let point = |i: i32| {
                    let (sin, cos) = (f64::from(i) * std::f64::consts::TAU / 32.0).sin_cos();
                    [centre[0] + cos * radius, centre[1] + 0.05, centre[2] + sin * radius]
                };
                for i in 0..32 {
                    if let Some((a, b)) = camera.segment(point(i), point(i + 1)) {
                        // Мягкое свечение под яркой линией.
                        line(c, a, b, 6.0, color & 0x00FF_FFFF | (color >> 26) << 24);
                        line(c, a, b, 2.0, color);
                    }
                }
            }
        }
        if enabled(Module::PlaceEffect) {
            for (block, age) in &self.flashes {
                let fade = 1.0 - age / 0.6;
                let rgb = color_of(Module::PlaceEffect);
                block_faces(c, camera, *block, rgb | ((fade * 110.0) as u32) << 24);
                block_box(c, camera, *block, 2.0, rgb | ((fade * 255.0) as u32) << 24);
            }
        }
        if enabled(Module::BreakEffect) {
            let rgb = color_of(Module::BreakEffect);
            for (from, v, age) in &self.debris {
                let t = f64::from(*age);
                let p = [from[0] + v[0] * t, from[1] + v[1] * t - 6.0 * t * t, from[2] + v[2] * t];
                if let Some((x, y)) = camera.project(p) {
                    let alpha = ((1.0 - age / 0.8) * 255.0) as u32;
                    c.fill(x - 1.0, y - 1.0, 3.0, 3.0, rgb | alpha << 24);
                }
            }
        }
        if enabled(Module::Trail) {
            self.draw_trail(c, cfg, camera);
        }
    }

    /// Широкая лента из спины или линия по земле.
    fn draw_trail(&self, c: &mut Canvas, cfg: &Config, camera: &Camera) {
        let white = options::rgb(cfg.opt(Module::Trail, "color"), c.accent, self.clock);
        let back = cfg.opt(Module::Trail, "style") == 0;
        let width = cfg.opt(Module::Trail, "width");
        let half = [0.12, 0.25, 0.45, 0.65][width];
        for pair in self.trail.windows(2) {
            let fade = (1.0 - pair[1].1 / self.trail_life).clamp(0.0, 1.0);
            let at = |p: [f64; 3], y: f64| [p[0], p[1] + y, p[2]];
            let (a, b) = (pair[0].0, pair[1].0);
            if !back {
                let color = white | ((fade * 200.0) as u32) << 24;
                if let Some((p, q)) = camera.segment(at(a, 0.02), at(b, 0.02)) {
                    line(c, p, q, [1.0, 2.0, 4.0, 6.0][width], color);
                }
                continue;
            }
            // От первого лица начало ленты у самых глаз: пропускаем.
            if camera.near(a, 0.9) || camera.near(b, 0.9) {
                continue;
            }
            // Уже к концу; середина туловища на высоте 1.05.
            let h = half * f64::from(0.4 + 0.6 * fade);
            let top = camera.segment(at(a, 1.05 + h), at(b, 1.05 + h));
            let bottom = camera.segment(at(a, 1.05 - h), at(b, 1.05 - h));
            if let (Some(top), Some(bottom)) = (top, bottom) {
                quad(c, [top.0, top.1, bottom.1, bottom.0], white | ((fade * 90.0) as u32) << 24);
                let edge = white | ((fade * 210.0) as u32) << 24;
                line(c, top.0, top.1, 1.0, edge);
                line(c, bottom.0, bottom.1, 1.0, edge);
            }
        }
    }
}

pub struct Camera {
    eye: [f64; 3],
    right: [f64; 3],
    up: [f64; 3],
    forward: [f64; 3],
    scale: f64,
    centre: (f64, f64),
    /// Где на экране модель игрока (x0, y0, x1, y1, глубина) в режиме F5.
    mask: Option<(f32, f32, f32, f32, f64)>,
    /// Камера перед лицом: всё, что за спиной, закрыто моделью.
    front: bool,
}

impl Camera {
    pub fn new(eye: [f64; 3], yaw: f32, pitch: f32, fov: f32, w: f32, h: f32) -> Camera {
        let (sy, cy) = f64::from(yaw).to_radians().sin_cos();
        let (sp, cp) = f64::from(pitch).to_radians().sin_cos();
        Camera {
            eye,
            right: [-cy, 0.0, -sy],
            up: [-sy * sp, cp, cy * sp],
            forward: [-sy * cp, -sp, cy * cp],
            // FOV в Minecraft вертикальный.
            scale: f64::from(h) / 2.0 / (f64::from(fov).to_radians() / 2.0).tan(),
            centre: (f64::from(w) / 2.0, f64::from(h) / 2.0),
            mask: None,
            front: false,
        }
    }
    /// Камера с учётом F5: в 4 блоках за спиной или перед лицом.
    pub fn view(
        view: usize,
        eye: [f64; 3],
        yaw: f32,
        pitch: f32,
        wall: Option<f64>,
        fov: f32,
        w: f32,
        h: f32,
    ) -> Camera {
        if view == 0 {
            return Camera::new(eye, yaw, pitch, fov, w, h);
        }
        let look = Camera::new(eye, yaw, pitch, fov, w, h).forward;
        // Игра придвигает камеру, если сзади или спереди стена.
        let reach = wall.map_or(4.0, |d| (d - 0.2).clamp(0.3, 4.0));
        let (distance, yaw, pitch) = if view == 1 {
            (-reach, yaw, pitch)
        } else {
            (reach, yaw + 180.0, -pitch)
        };
        let at = std::array::from_fn(|i| eye[i] + look[i] * distance);
        let mut camera = Camera::new(at, yaw, pitch, fov, w, h);
        camera.front = view == 2;
        // Прямоугольник вокруг модели: то, что за ней, не рисуем.
        let feet = [eye[0], eye[1] - EYE, eye[2]];
        let head = [eye[0], eye[1] + 0.25, eye[2]];
        if let (Some(low), Some(high)) = (camera.project(feet), camera.project(head)) {
            let depth = camera.depth(eye);
            let half = (0.32 / depth * camera.scale) as f32;
            camera.mask = Some((
                low.0.min(high.0) - half,
                high.1.min(low.1),
                low.0.max(high.0) + half,
                high.1.max(low.1),
                depth,
            ));
        }
        camera
    }
    /// Точка на экране, если она не за спиной модели (вид спереди).
    pub fn seen(&self, p: [f64; 3]) -> Option<(f32, f32)> {
        let at = self.project(p)?;
        if let Some((x0, y0, x1, y1, depth)) = self.mask
            && self.front
            && self.depth(p) > depth + 0.05
            && at.0 > x0
            && at.0 < x1
            && at.1 > y0
            && at.1 < y1
        {
            return None;
        }
        Some(at)
    }
    /// Ближе ли точка к камере по горизонтали, чем `radius`.
    pub fn near(&self, p: [f64; 3], radius: f64) -> bool {
        (p[0] - self.eye[0]).hypot(p[2] - self.eye[2]) < radius
    }
    fn depth(&self, p: [f64; 3]) -> f64 {
        (0..3).map(|i| self.forward[i] * (p[i] - self.eye[i])).sum()
    }
    /// Отрезок на экране. Часть за спиной обрезается, а не прячет всю линию.
    pub fn segment(&self, a: [f64; 3], b: [f64; 3]) -> Option<((f32, f32), (f32, f32))> {
        const NEAR: f64 = 0.25;
        let (da, db) = (self.depth(a), self.depth(b));
        if da < NEAR && db < NEAR {
            return None;
        }
        let cut = |from: [f64; 3], to: [f64; 3], df: f64, dt: f64| {
            let t = (NEAR - df) / (dt - df);
            std::array::from_fn(|i| from[i] + (to[i] - from[i]) * t)
        };
        let a2 = if da < NEAR { cut(a, b, da, db) } else { a };
        let b2 = if db < NEAR { cut(b, a, db, da) } else { b };
        let (p, q) = (self.project(a2)?, self.project(b2)?);
        if let Some((x0, y0, x1, y1, depth)) = self.mask {
            let (x, y) = ((p.0 + q.0) / 2.0, (p.1 + q.1) / 2.0);
            let behind = (self.depth(a2) + self.depth(b2)) / 2.0 > depth - 0.3;
            if behind && x > x0 && x < x1 && y > y0 && y < y1 {
                return None;
            }
        }
        Some((p, q))
    }
    pub fn project(&self, point: [f64; 3]) -> Option<(f32, f32)> {
        let d = [
            point[0] - self.eye[0],
            point[1] - self.eye[1],
            point[2] - self.eye[2],
        ];
        let dot = |a: [f64; 3]| a[0] * d[0] + a[1] * d[1] + a[2] * d[2];
        let depth = dot(self.forward);
        (depth > 0.2).then(|| {
            (
                (self.centre.0 + dot(self.right) / depth * self.scale) as f32,
                (self.centre.1 - dot(self.up) / depth * self.scale) as f32,
            )
        })
    }
}

/// Четырёхугольник всегда в одном порядке обхода, как у `line`.
pub fn quad(c: &mut Canvas, mut p: [(f32, f32); 4], color: u32) {
    let area: f32 = (0..4)
        .map(|i| p[i].0 * p[(i + 1) % 4].1 - p[(i + 1) % 4].0 * p[i].1)
        .sum();
    if area > 0.0 {
        p.reverse();
    }
    let [a, b, d, e] = p.map(|(x, y)| Point { x, y });
    c.out.push(Shape::Quad(QuadShape {
        corners: (a, b, d, e),
        color,
    }));
}

pub fn line(c: &mut Canvas, a: (f32, f32), b: (f32, f32), width: f32, color: u32) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let length = dx.hypot(dy);
    if length < 0.01 || length > 4000.0 {
        return;
    }
    let (nx, ny) = (-dy / length * width / 2.0, dx / length * width / 2.0);
    let point = |x, y| Point { x, y };
    c.out.push(Shape::Quad(QuadShape {
        corners: (
            point(a.0 + nx, a.1 + ny),
            point(b.0 + nx, b.1 + ny),
            point(b.0 - nx, b.1 - ny),
            point(a.0 - nx, a.1 - ny),
        ),
        color,
    }));
}

/// Снежинки вокруг игрока: положение зависит только от номера и времени.
pub fn world_particles(c: &mut Canvas, cfg: &Config, camera: &Camera, at: [f64; 3], time: f32) {
    let count = [30, 60, 120][cfg.opt(Module::WorldParticles, "count")];
    let size = [1.0, 2.0, 3.0][cfg.opt(Module::WorldParticles, "size")];
    let fall = [0.2, 0.4, 1.2][cfg.opt(Module::WorldParticles, "speed")];
    for i in 0..count as u32 {
        let seed = f64::from(i) * 12.9898;
        let rand = |k: f64| ((seed + k).sin() * 43758.5453).rem_euclid(1.0);
        // Частицы привязаны к миру и повторяются каждые 16 блоков.
        let wrap = |base: f64, centre: f64| (base - centre + 8.0).rem_euclid(16.0) - 8.0 + centre;
        let point = [
            wrap(rand(1.0) * 16.0, at[0]),
            at[1] - 1.0 + (rand(2.0) * 6.0 - f64::from(time) * fall).rem_euclid(6.0),
            wrap(rand(3.0) * 16.0, at[2]),
        ];
        if let Some((x, y)) = camera.project(point) {
            let rgb = options::rgb(cfg.opt(Module::WorldParticles, "color"), c.accent, time);
            c.fill(x, y, size, size, 0xB000_0000 | rgb);
        }
    }
}

/// Контур блока, на который смотришь.
pub fn block_box(c: &mut Canvas, camera: &Camera, block: [i32; 3], width: f32, color: u32) {
    let corner = |i: usize| {
        [
            f64::from(block[0]) + (i & 1) as f64,
            f64::from(block[1]) + (i >> 1 & 1) as f64,
            f64::from(block[2]) + (i >> 2 & 1) as f64,
        ]
    };
    for a in 0..8 {
        for bit in [1, 2, 4] {
            if a & bit == 0
                && let Some((p, q)) = camera.segment(corner(a), corner(a | bit))
            {
                line(c, p, q, width, color);
            }
        }
    }
}


/// Огоньки с хвостами кружат у пояса. На огонёк: 4 отрезка и точка.
pub fn orbit(c: &mut Canvas, cfg: &Config, camera: &Camera, at: [f64; 3], time: f32) {
    let count = cfg.opt(Module::Orbit, "count") + 1;
    let speed = [1.1, 2.2, 4.0][cfg.opt(Module::Orbit, "speed")];
    let radius = [0.6, 1.0, 1.5][cfg.opt(Module::Orbit, "radius")];
    let size = [2.0, 3.0, 5.0][cfg.opt(Module::Orbit, "size")];
    let turn = f64::from(time) * speed;
    let rgb = options::rgb(cfg.opt(Module::Orbit, "color"), c.accent, time);
    for orb in 0..count {
        let start = turn + orb as f64 * std::f64::consts::TAU / count as f64;
        let point = |step: u32| {
            let angle = start - f64::from(step) * 0.22;
            let (sin, cos) = angle.sin_cos();
            let height = 0.7 + (angle * 1.5).sin() * 0.3;
            [at[0] + cos * radius, at[1] + height, at[2] + sin * radius]
        };
        let mut from = point(0);
        for step in 1..=4 {
            let to = point(step);
            if let Some((p, q)) = camera.segment(from, to) {
                let alpha = 240 - step * 50;
                let width = size * (1.0 - step as f32 * 0.18);
                line(c, p, q, width, rgb | alpha << 24);
                if step == 1 {
                    c.fill(p.0 - size / 2.0, p.1 - size / 2.0, size, size, 0xFF00_0000 | rgb);
                }
            }
            from = to;
        }
    }
}

/// Углы и пояс чанка, в котором стоишь.
pub fn chunk_border(c: &mut Canvas, camera: &Camera, at: [f64; 3], tall: f64, rgb: u32) {
    let (x0, z0) = ((at[0] / 16.0).floor() * 16.0, (at[2] / 16.0).floor() * 16.0);
    let y = at[1].floor();
    let mut segment = |a: [f64; 3], b: [f64; 3]| {
        if let Some((p, q)) = camera.segment(a, b) {
            line(c, p, q, 1.0, 0xA000_0000 | rgb);
        }
    };
    for (x, z) in [(x0, z0), (x0 + 16.0, z0), (x0 + 16.0, z0 + 16.0), (x0, z0 + 16.0)] {
        segment([x, y - 4.0, z], [x, y + tall, z]);
    }
    segment([x0, y + 0.05, z0], [x0 + 16.0, y + 0.05, z0]);
    segment([x0 + 16.0, y + 0.05, z0], [x0 + 16.0, y + 0.05, z0 + 16.0]);
    segment([x0 + 16.0, y + 0.05, z0 + 16.0], [x0, y + 0.05, z0 + 16.0]);
    segment([x0, y + 0.05, z0 + 16.0], [x0, y + 0.05, z0]);
}

/// Штрихи от краёв к центру при беге и полёте.
pub fn speed_lines(c: &mut Canvas, count: u32, speed: f64, time: f32, w: f32, h: f32) {
    let power = ((speed - 4.8) / 8.0).clamp(0.0, 1.0) as f32;
    if power <= 0.0 {
        return;
    }
    for i in 0..count {
        let angle = i as f32 * 2.399;
        let t = (time * 2.5 + i as f32 * 0.37).fract();
        let (sin, cos) = angle.sin_cos();
        let at = |r: f32| (w / 2.0 + cos * w * r, h / 2.0 + sin * h * r);
        let color = 0x00FF_FFFF | ((power * t * 170.0) as u32) << 24;
        line(c, at(0.32 + t * 0.2), at(0.42 + t * 0.25), 1.0, color);
    }
}

/// Залитые грани блока, видимые из камеры.
pub fn block_faces(c: &mut Canvas, camera: &Camera, block: [i32; 3], color: u32) {
    let lo = [0, 1, 2].map(|i| f64::from(block[i]));
    for axis in 0..3 {
        for side in [0.0, 1.0] {
            let plane = lo[axis] + side;
            let visible = if side > 0.0 { camera.eye[axis] > plane } else { camera.eye[axis] < plane };
            if !visible {
                continue;
            }
            let (u, v) = ((axis + 1) % 3, (axis + 2) % 3);
            let corner = |du: f64, dv: f64| {
                let mut p = lo;
                p[axis] = plane;
                p[u] += du;
                p[v] += dv;
                camera.project(p)
            };
            if let (Some(a), Some(b), Some(d), Some(e)) =
                (corner(0.0, 0.0), corner(1.0, 0.0), corner(1.0, 1.0), corner(0.0, 1.0))
            {
                quad(c, [a, b, d, e], color);
            }
        }
    }
}

/// Дуга полёта предмета. Стены берутся из увиденных блоков (см. blocks.rs),
/// а где их нет — уровень `ground`.
pub struct Throw<'a> {
    pub eye: [f64; 3],
    pub yaw: f32,
    pub pitch: f32,
    /// Скорость игрока, блоков за тик: бросок её наследует.
    pub velocity: [f64; 3],
    pub ground: f64,
    /// Натяжение лука, 0..1.
    pub power: f64,
    pub blocks: &'a Blocks,
}

pub fn trajectory(c: &mut Canvas, camera: &Camera, throw: &Throw, item: &str, rgb: u32) {
    // (скорость, гравитация, поправка угла: зелья кидаются выше прицела)
    let (speed, gravity, lift): (f64, f64, f64) = match item.rsplit(':').next().unwrap_or("") {
        "bow" => (3.0 * throw.power, 0.05, 0.0),
        "crossbow" => (3.15, 0.05, 0.0),
        "trident" => (2.5, 0.05, 0.0),
        "ender_pearl" | "snowball" | "egg" => (1.5, 0.03, 0.0),
        "wind_charge" => (1.5, 0.0, 0.0),
        "splash_potion" | "lingering_potion" => (0.5, 0.05, -20.0),
        "experience_bottle" => (0.7, 0.07, -20.0),
        _ => return,
    };
    let arrow = matches!(item.rsplit(':').next(), Some("bow" | "crossbow" | "trident"));
    let (sy, cy) = f64::from(throw.yaw).to_radians().sin_cos();
    let pitch = f64::from(throw.pitch);
    let flat = pitch.to_radians().cos();
    let mut dir = [-sy * flat, -(pitch + lift).to_radians().sin(), cy * flat];
    let length = dir.iter().map(|d| d * d).sum::<f64>().sqrt();
    for d in &mut dir {
        *d /= length;
    }
    let mut v = [0, 1, 2].map(|i| dir[i] * speed + throw.velocity[i]);
    let mut p = [throw.eye[0], throw.eye[1] - 0.1, throw.eye[2]];
    // Начало рисуется от руки и за несколько тиков сходится с настоящим путём,
    // иначе от первого лица дуга сливается в точку.
    let hand = [-cy * 0.35, -0.3, -sy * 0.35];
    let shown = |p: [f64; 3], tick: f64| {
        let k = (1.0 - tick / 14.0).max(0.0);
        [p[0] + hand[0] * k, p[1] + hand[1] * k, p[2] + hand[2] * k]
    };
    let mut last = shown(p, 0.0);
    // (точка, тик, ось поверхности, блок)
    let mut landing = None;
    for tick in 1..=160 {
        // Порядок как в игре: у стрел и трезубца сначала перемещение,
        // у бросаемых предметов — гравитация и сопротивление.
        let old = p;
        if !arrow {
            v[1] -= gravity;
            for part in &mut v {
                *part *= 0.99;
            }
        }
        for i in 0..3 {
            p[i] += v[i];
        }
        if arrow {
            for part in &mut v {
                *part *= 0.99;
            }
            v[1] -= gravity;
        }
        if let Some((at, axis, block)) = throw.blocks.hit(old, p) {
            p = at;
            landing = Some((p, tick, axis, Some(block)));
        } else if p[1] <= throw.ground && old[1] > throw.ground {
            let t = (old[1] - throw.ground) / (old[1] - p[1]).max(1e-6);
            p = [0, 1, 2].map(|i| old[i] + (p[i] - old[i]) * t.clamp(0.0, 1.0));
            landing = Some((p, tick, 1, None));
        }
        let next = shown(p, f64::from(tick));
        if let Some((a, b)) = camera.segment(last, next) {
            line(c, a, b, 4.0, rgb | 0x4000_0000);
            line(c, a, b, 1.5, rgb | 0xFF00_0000);
        }
        last = next;
        if landing.is_some() {
            break;
        }
    }
    let Some((at, ticks, axis, block)) = landing else { return };
    if let Some(block) = block {
        block_faces(c, camera, block, rgb | 0x3000_0000);
        block_box(c, camera, block, 1.0, rgb | 0xC000_0000);
    }
    // Круг лежит на той грани, в которую прилетит предмет.
    let (u, w) = ((axis + 1) % 3, (axis + 2) % 3);
    let point = |i: i32, r: f64| {
        let (sin, cos) = (f64::from(i) * std::f64::consts::TAU / 24.0).sin_cos();
        let mut p = at;
        p[u] += cos * r;
        p[w] += sin * r;
        p
    };
    for r in [0.2, 0.5] {
        for i in 0..24 {
            if let Some((a, b)) = camera.segment(point(i, r), point(i + 1, r)) {
                line(c, a, b, 2.0, rgb | 0xFF00_0000);
            }
        }
    }
    if let Some((x, y)) = camera.project([at[0], at[1] + 0.9, at[2]]) {
        let meters = (at[0] - throw.eye[0]).hypot(at[2] - throw.eye[2]);
        let label = format!("{meters:.0}m  {:.1}s", ticks as f32 / 20.0);
        let ink = c.ink;
        let back = c.back;
        let width = horizon_mod_sdk::render::text_width(&label) + 6.0;
        c.fill(x - width / 2.0, y - 6.0, width, 11.0, back);
        c.text(x - width / 2.0 + 3.0, y - 4.0, &label, ink);
    }
}
