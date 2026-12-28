//! Эффекты: кольцо прыжка и след (3D-точки, спроецированные на HUD), частицы удара.
use crate::{config::Module, draw::Canvas};
use horizon_mod_sdk::{
    render::{Point, QuadShape, Shape},
};

const RING_LIFE: f32 = 0.7;
const TRAIL_LIFE: f32 = 0.8;
const PARTICLE_LIFE: f32 = 0.35;
pub const EYE: f64 = 1.62;

#[derive(Default)]
pub struct Effects {
    /// (центр на земле, возраст)
    rings: Vec<([f64; 3], f32)>,
    trail: Vec<([f64; 3], f32)>,
    bursts: Vec<f32>,
    bubbles: Vec<f32>,
    /// (точка, поворот, возраст)
    steps: Vec<([f64; 3], f32, f32)>,
    left_foot: bool,
    /// Сколько ещё показывать надпись крита.
    pub crit_left: f32,
}

impl Effects {
    pub fn jump(&mut self, at: [f64; 3]) {
        if self.rings.len() >= 3 {
            self.rings.remove(0);
        }
        self.rings.push((at, 0.0));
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
    pub fn step_to(&mut self, at: [f64; 3]) {
        let far = self.trail.last().is_none_or(|(p, _)| {
            (p[0] - at[0]).hypot(p[2] - at[2]) > 0.12 || (p[1] - at[1]).abs() > 0.12
        });
        if far {
            if self.trail.len() >= 72 {
                self.trail.remove(0);
            }
            self.trail.push((at, 0.0));
        }
    }
    pub fn age(&mut self, seconds: f32) {
        for (_, age) in self.rings.iter_mut().chain(self.trail.iter_mut()) {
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
        self.trail.retain(|t| t.1 < TRAIL_LIFE);
        self.bursts.retain(|b| *b < PARTICLE_LIFE);
    }

    pub fn draw(
        &self,
        c: &mut Canvas,
        enabled: impl Fn(Module) -> bool,
        camera: Option<&Camera>,
        w: f32,
        h: f32,
    ) {
        let white = 0x00FF_FFFF;
        if enabled(Module::Particles) {
            for age in &self.bursts {
                let t = age / PARTICLE_LIFE;
                let color = white | (((1.0 - t) * 255.0) as u32) << 24;
                for i in 0..10 {
                    let angle = i as f32 * 0.628 + 0.3;
                    let radius = 6.0 + t * (18.0 + (i % 3) as f32 * 7.0);
                    let (sin, cos) = angle.sin_cos();
                    c.fill(w / 2.0 + cos * radius, h / 2.0 + sin * radius, 2.0, 2.0, color);
                }
            }
        }
        for age in &self.bubbles {
            let t = age / PARTICLE_LIFE;
            let color = white | (((1.0 - t) * 220.0) as u32) << 24;
            let radius = 4.0 + t * 18.0;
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
            for (centre, age) in &self.rings {
                let t = age / RING_LIFE;
                let radius = 0.4 + f64::from(t) * 1.4;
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
            for pair in self.trail.windows(2) {
                let t = pair[1].1 / TRAIL_LIFE;
                let color = white | (((1.0 - t) * 200.0) as u32) << 24;
                let lift = |v: [f64; 3]| [v[0], v[1] + 0.02, v[2]];
                if let Some((a, b)) = camera.segment(lift(pair[0].0), lift(pair[1].0)) {
                    line(c, a, b, 2.0, color);
                }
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
pub fn world_particles(c: &mut Canvas, camera: &Camera, at: [f64; 3], time: f32) {
    for i in 0..60u32 {
        let seed = f64::from(i) * 12.9898;
        let rand = |k: f64| ((seed + k).sin() * 43758.5453).rem_euclid(1.0);
        // Частицы привязаны к миру и повторяются каждые 16 блоков.
        let wrap = |base: f64, centre: f64| (base - centre + 8.0).rem_euclid(16.0) - 8.0 + centre;
        let point = [
            wrap(rand(1.0) * 16.0, at[0]),
            at[1] - 1.0 + (rand(2.0) * 6.0 - f64::from(time) * 0.4).rem_euclid(6.0),
            wrap(rand(3.0) * 16.0, at[2]),
        ];
        if let Some((x, y)) = camera.project(point) {
            c.fill(x, y, 2.0, 2.0, 0xB0FF_FFFF);
        }
    }
}

/// Контур блока, на который смотришь.
pub fn block_box(c: &mut Canvas, camera: &Camera, block: [i32; 3]) {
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
                line(c, p, q, 1.0, 0xFFFF_FFFF);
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

/// Три огонька с хвостами кружат у пояса.
pub fn orbit(c: &mut Canvas, camera: &Camera, at: [f64; 3], time: f32) {
    for orb in 0..3 {
        for tail in 0..8 {
            let angle = f64::from(time) * 2.2 + f64::from(orb) * 2.094 - f64::from(tail) * 0.12;
            let (sin, cos) = angle.sin_cos();
            let height = 0.6 + (angle * 1.5).sin() * 0.3;
            if let Some((x, y)) = camera.project([at[0] + cos, at[1] + height, at[2] + sin]) {
                let size = 4.0 - tail as f32 * 0.4;
                let color = 0x00FF_FFFF | (255 - tail * 28) << 24;
                c.fill(x - size / 2.0, y - size / 2.0, size, size, color);
            }
        }
    }
}

/// Углы и пояс чанка, в котором стоишь.
pub fn chunk_border(c: &mut Canvas, camera: &Camera, at: [f64; 3]) {
    let (x0, z0) = ((at[0] / 16.0).floor() * 16.0, (at[2] / 16.0).floor() * 16.0);
    let y = at[1].floor();
    let mut segment = |a: [f64; 3], b: [f64; 3]| {
        if let Some((p, q)) = camera.segment(a, b) {
            line(c, p, q, 1.0, 0xA0FF_FFFF);
        }
    };
    for (x, z) in [(x0, z0), (x0 + 16.0, z0), (x0 + 16.0, z0 + 16.0), (x0, z0 + 16.0)] {
        segment([x, y - 4.0, z], [x, y + 12.0, z]);
    }
    segment([x0, y + 0.05, z0], [x0 + 16.0, y + 0.05, z0]);
    segment([x0 + 16.0, y + 0.05, z0], [x0 + 16.0, y + 0.05, z0 + 16.0]);
    segment([x0 + 16.0, y + 0.05, z0 + 16.0], [x0, y + 0.05, z0 + 16.0]);
    segment([x0, y + 0.05, z0 + 16.0], [x0, y + 0.05, z0]);
}

/// Штрихи от краёв к центру при беге и полёте.
pub fn speed_lines(c: &mut Canvas, speed: f64, time: f32, w: f32, h: f32) {
    let power = ((speed - 4.8) / 8.0).clamp(0.0, 1.0) as f32;
    if power <= 0.0 {
        return;
    }
    for i in 0..28 {
        let angle = i as f32 * 2.399;
        let t = (time * 2.5 + i as f32 * 0.37).fract();
        let (sin, cos) = angle.sin_cos();
        let at = |r: f32| (w / 2.0 + cos * w * r, h / 2.0 + sin * h * r);
        let color = 0x00FF_FFFF | ((power * t * 170.0) as u32) << 24;
        line(c, at(0.32 + t * 0.2), at(0.42 + t * 0.25), 1.0, color);
    }
}
