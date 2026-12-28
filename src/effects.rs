//! Эффекты: кольцо прыжка и след (3D-точки, спроецированные на HUD), частицы удара.
use crate::{
    config::{Config, Module},
    draw::Canvas,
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
        let white = 0x00FF_FFFF;
        let enabled = |m| cfg.is_on(m);
        if enabled(Module::Particles) {
            for age in &self.bursts {
                let t = age / PARTICLE_LIFE;
                let color = white | (((1.0 - t) * 255.0) as u32) << 24;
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
            let color = white | (((1.0 - t) * 220.0) as u32) << 24;
            let radius = 4.0 + t * [10.0, 18.0, 32.0][cfg.opt(Module::HitBubble, "size")];
            let at = |i: i32| {
                let (sin, cos) = (i as f32 * std::f32::consts::TAU / 24.0).sin_cos();
                (w / 2.0 + cos * radius, h / 2.0 + sin * radius)
            };
            for i in 0..24 {
                line(c, at(i), at(i + 1), 1.0, color);
            }
        }
        let Some(camera) = camera else { return };
        if enabled(Module::Footprints) {
            for (at, yaw, age) in &self.steps {
                let color = white | (((1.0 - age / 4.0) * 190.0) as u32) << 24;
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
                let color = white | (((1.0 - t) * 255.0) as u32) << 24;
                let point = |i: i32| {
                    let (sin, cos) = (f64::from(i) * std::f64::consts::TAU / 32.0).sin_cos();
                    [centre[0] + cos * radius, centre[1] + 0.05, centre[2] + sin * radius]
                };
                for i in 0..32 {
                    if let Some((a, b)) = camera.segment(point(i), point(i + 1)) {
                        line(c, a, b, 2.0, color);
                    }
                }
            }
        }
        if enabled(Module::Trail) {
            self.draw_trail(c, cfg, camera);
        }
    }

    /// Широкая лента из спины или линия по земле.
    fn draw_trail(&self, c: &mut Canvas, cfg: &Config, camera: &Camera) {
        let back = cfg.opt(Module::Trail, "style") == 0;
        let width = cfg.opt(Module::Trail, "width");
        let half = [0.12, 0.25, 0.45, 0.65][width];
        for pair in self.trail.windows(2) {
            let fade = (1.0 - pair[1].1 / self.trail_life).clamp(0.0, 1.0);
            let white = 0x00FF_FFFF;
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
        let (distance, yaw, pitch) = if view == 1 {
            (-4.0, yaw, pitch)
        } else {
            (wall.map_or(4.0, |d| (d - 0.2).clamp(0.3, 4.0)), yaw + 180.0, -pitch)
        };
        let at = std::array::from_fn(|i| eye[i] + look[i] * distance);
        let mut camera = Camera::new(at, yaw, pitch, fov, w, h);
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
fn quad(c: &mut Canvas, mut p: [(f32, f32); 4], color: u32) {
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
            c.fill(x, y, size, size, 0xB0FF_FFFF);
        }
    }
}

/// Контур блока, на который смотришь.
pub fn block_box(c: &mut Canvas, camera: &Camera, block: [i32; 3], width: f32) {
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
                line(c, p, q, width, 0xFFFF_FFFF);
            }
        }
    }
}

/// Примерная дуга полёта. Стены не учитываются: мод видит блоки только по взгляду.
pub fn trajectory(c: &mut Canvas, camera: &Camera, eye: [f64; 3], yaw: f32, pitch: f32, item: &str) {
    // (скорость блоков за тик, гравитация)
    let (speed, gravity) = match item.rsplit(':').next().unwrap_or("") {
        "bow" => (3.0, 0.05),
        "crossbow" => (3.15, 0.05),
        "trident" => (2.5, 0.05),
        "ender_pearl" | "snowball" | "egg" => (1.5, 0.03),
        "splash_potion" | "lingering_potion" | "experience_bottle" => (0.5, 0.05),
        _ => return,
    };
    let (sy, cy) = f64::from(yaw).to_radians().sin_cos();
    let (sp, cp) = f64::from(pitch).to_radians().sin_cos();
    let mut v = [-sy * cp * speed, -sp * speed, cy * cp * speed];
    let mut p = [eye[0], eye[1] - 0.1, eye[2]];
    let mut last = None;
    for _ in 0..80 {
        for i in 0..3 {
            p[i] += v[i];
            v[i] *= 0.99;
        }
        v[1] -= gravity;
        let point = camera.project(p);
        if let (Some(a), Some(b)) = (last, point) {
            line(c, a, b, 1.0, 0xD0FF_FFFF);
        }
        last = point;
        // Останавливаемся на уровне ног.
        if p[1] < eye[1] - EYE && v[1] < 0.0 {
            if let Some((x, y)) = point {
                c.fill(x - 3.0, y - 3.0, 6.0, 6.0, 0xC0FF_FFFF);
            }
            break;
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
                line(c, p, q, width, 0x00FF_FFFF | alpha << 24);
                if step == 1 {
                    c.fill(p.0 - size / 2.0, p.1 - size / 2.0, size, size, 0xFFFF_FFFF);
                }
            }
            from = to;
        }
    }
}

/// Углы и пояс чанка, в котором стоишь.
pub fn chunk_border(c: &mut Canvas, camera: &Camera, at: [f64; 3], tall: f64) {
    let (x0, z0) = ((at[0] / 16.0).floor() * 16.0, (at[2] / 16.0).floor() * 16.0);
    let y = at[1].floor();
    let mut segment = |a: [f64; 3], b: [f64; 3]| {
        if let Some((p, q)) = camera.segment(a, b) {
            line(c, p, q, 1.0, 0xA0FF_FFFF);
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
