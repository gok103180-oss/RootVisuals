//! Эффекты: кольцо прыжка и след (3D-точки, спроецированные на HUD), частицы удара.
use crate::{config::Module, draw::Canvas};
use horizon_mod_sdk::{
    game,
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
    pub fn step_to(&mut self, at: [f64; 3]) {
        let far = self.trail.last().is_none_or(|(p, _)| {
            (p[0] - at[0]).hypot(p[2] - at[2]) > 0.25
        });
        if far {
            if self.trail.len() >= 24 {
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
        self.bubbles.retain(|b| *b < PARTICLE_LIFE);
        self.crit_left = (self.crit_left - seconds).max(0.0);
        self.rings.retain(|r| r.1 < RING_LIFE);
        self.trail.retain(|t| t.1 < TRAIL_LIFE);
        self.bursts.retain(|b| *b < PARTICLE_LIFE);
    }

    pub fn draw(&self, c: &mut Canvas, enabled: impl Fn(Module) -> bool, fov: f32, w: f32, h: f32) {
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
        if self.rings.is_empty() && self.trail.is_empty() {
            return;
        }
        let Some(p) = game::get_player() else { return };
        let camera = Camera::new([p.x, p.y + EYE, p.z], p.yaw, p.pitch, fov, w, h);
        if enabled(Module::JumpCircle) {
            for (centre, age) in &self.rings {
                let t = age / RING_LIFE;
                let radius = 0.4 + f64::from(t) * 1.4;
                let color = white | (((1.0 - t) * 255.0) as u32) << 24;
                let points: Vec<_> = (0..=32)
                    .map(|i| {
                        let (sin, cos) = (f64::from(i) * std::f64::consts::TAU / 32.0).sin_cos();
                        camera.project([
                            centre[0] + cos * radius,
                            centre[1] + 0.05,
                            centre[2] + sin * radius,
                        ])
                    })
                    .collect();
                for pair in points.windows(2) {
                    if let [Some(a), Some(b)] = pair {
                        line(c, *a, *b, 2.0, color);
                    }
                }
            }
        }
        if enabled(Module::Trail) {
            for pair in self.trail.windows(2) {
                let t = pair[1].1 / TRAIL_LIFE;
                let color = white | (((1.0 - t) * 200.0) as u32) << 24;
                let lift = |v: [f64; 3]| [v[0], v[1] + 0.1, v[2]];
                if let (Some(a), Some(b)) =
                    (camera.project(lift(pair[0].0)), camera.project(lift(pair[1].0)))
                {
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
        }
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
    if length < 0.01 || length > 600.0 {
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
        camera.project([
            f64::from(block[0]) + (i & 1) as f64,
            f64::from(block[1]) + (i >> 1 & 1) as f64,
            f64::from(block[2]) + (i >> 2 & 1) as f64,
        ])
    };
    let corners: Vec<_> = (0..8).map(corner).collect();
    for a in 0..8 {
        for bit in [1, 2, 4] {
            if a & bit == 0
                && let (Some(p), Some(q)) = (corners[a], corners[a | bit])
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
