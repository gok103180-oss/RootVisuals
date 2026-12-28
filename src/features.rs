//! Косметика вокруг игрока, графики и частицы.
use crate::{
    config::{Config, Module},
    draw::Canvas,
    effects::{Camera, line, quad},
    options,
};
use std::f64::consts::TAU;

fn color(c: &Canvas, cfg: &Config, m: Module, time: f32) -> u32 {
    options::rgb(cfg.opt(m, "color"), c.accent, time)
}

/// Окружность в мире.
fn ring(c: &mut Canvas, camera: &Camera, centre: [f64; 3], r: f64, parts: i32, width: f32, argb: u32) {
    let point = |i: i32| {
        let (sin, cos) = (f64::from(i) * TAU / f64::from(parts)).sin_cos();
        [centre[0] + cos * r, centre[1], centre[2] + sin * r]
    };
    for i in 0..parts {
        if let Some((a, b)) = camera.segment(point(i), point(i + 1)) {
            line(c, a, b, width, argb);
        }
    }
}

/// Всё, что крепится к игроку. `third` — вид от третьего лица (F5).
pub fn cosmetics(
    c: &mut Canvas,
    cfg: &Config,
    camera: &Camera,
    feet: [f64; 3],
    eye: f64,
    yaw: f32,
    third: bool,
    time: f32,
) {
    let up = |y: f64| [feet[0], feet[1] + y, feet[2]];
    let head = eye + 0.25;
    if third && cfg.is_on(Module::ChinaHat) {
        let rgb = color(c, cfg, Module::ChinaHat, time);
        let r = [0.42, 0.55, 0.75][cfg.opt(Module::ChinaHat, "size")];
        let top = camera.project(up(head + 0.32));
        let rim = |i: i32| {
            let (sin, cos) = (f64::from(i) * TAU / 24.0).sin_cos();
            camera.project([feet[0] + cos * r, feet[1] + head, feet[2] + sin * r])
        };
        for i in 0..24 {
            if let (Some(t), Some(a), Some(b)) = (top, rim(i), rim(i + 1)) {
                quad(c, [t, t, a, b], rgb | 0x6000_0000);
                line(c, a, b, 1.5, rgb | 0xF000_0000);
            }
        }
    }
    if third && cfg.is_on(Module::Halo) {
        let rgb = color(c, cfg, Module::Halo, time);
        let bob = f64::from((time * 2.0).sin()) * 0.04;
        ring(c, camera, up(head + 0.22 + bob), 0.3, 20, 3.0, rgb | 0x5000_0000);
        ring(c, camera, up(head + 0.22 + bob), 0.3, 20, 1.0, rgb | 0xFF00_0000);
    }
    if third && cfg.is_on(Module::Wings) {
        let rgb = color(c, cfg, Module::Wings, time);
        let k = [0.7, 1.0, 1.4][cfg.opt(Module::Wings, "size")];
        let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
        let flap = f64::from((time * 3.0).sin()) * 0.25 + 0.45;
        // (вбок, вверх) по краю крыла.
        const EDGE: [(f64, f64); 6] =
            [(0.05, 1.3), (0.5, 1.75), (1.1, 1.85), (0.95, 1.35), (0.7, 1.0), (0.1, 1.05)];
        for side in [-1.0, 1.0] {
            let point = |(out, y): (f64, f64)| {
                let across = out * k * f64::cos(flap) * side;
                let back = 0.18 + out * k * f64::sin(flap);
                camera.project([
                    feet[0] + cos * across + sin * back,
                    feet[1] + 1.3 + (y - 1.3) * k,
                    feet[2] + sin * across - cos * back,
                ])
            };
            let root = point(EDGE[0]);
            for i in 1..5 {
                if let (Some(r), Some(a), Some(b)) = (root, point(EDGE[i]), point(EDGE[i + 1])) {
                    quad(c, [r, r, a, b], rgb | 0x5000_0000);
                }
            }
            for i in 0..6 {
                if let (Some(a), Some(b)) = (point(EDGE[i]), point(EDGE[(i + 1) % 6])) {
                    line(c, a, b, 1.5, rgb | 0xE000_0000);
                }
            }
        }
    }
    if cfg.is_on(Module::AuraRings) {
        let rgb = color(c, cfg, Module::AuraRings, time);
        for i in 0..3 {
            let t = (time * 0.6 + i as f32 / 3.0).fract();
            let alpha = ((std::f32::consts::PI * t).sin() * 220.0) as u32;
            ring(c, camera, up(f64::from(t) * 1.8), 0.7, 20, 1.5, rgb | alpha << 24);
        }
    }
    if cfg.is_on(Module::Spiral) {
        let rgb = color(c, cfg, Module::Spiral, time);
        for strand in 0..2 {
            let point = |i: i32| {
                let t = f64::from(i) / 24.0;
                let a = t * TAU * 1.5 + f64::from(time) * 3.0 + f64::from(strand) * TAU / 2.0;
                [feet[0] + a.cos() * 0.8, feet[1] + t * 2.0, feet[2] + a.sin() * 0.8]
            };
            for i in 0..24 {
                if let Some((a, b)) = camera.segment(point(i), point(i + 1)) {
                    line(c, a, b, 2.0, rgb | ((230 - i * 7) as u32) << 24);
                }
            }
        }
    }
}

/// Светлячки: плавают вокруг игрока и мигают.
pub fn fireflies(c: &mut Canvas, cfg: &Config, camera: &Camera, at: [f64; 3], time: f32) {
    let rgb = color(c, cfg, Module::Fireflies, time);
    let count = [12, 24, 48][cfg.opt(Module::Fireflies, "count")];
    let t = f64::from(time);
    for i in 0..count {
        let seed = f64::from(i) * 7.131;
        let rand = |k: f64| ((seed + k).sin() * 43758.5453).rem_euclid(1.0);
        let wrap = |base: f64, centre: f64| (base - centre + 7.0).rem_euclid(14.0) - 7.0 + centre;
        let point = [
            wrap(rand(1.0) * 14.0 + (t * 0.5 + seed).sin(), at[0]),
            at[1] + 0.3 + rand(2.0) * 2.5 + (t * 0.9 + seed).sin() * 0.3,
            wrap(rand(3.0) * 14.0 + (t * 0.4 + seed).cos(), at[2]),
        ];
        if let Some((x, y)) = camera.project(point) {
            let glow = ((t * 2.0 + seed).sin() * 0.5 + 0.5) as f32;
            c.fill(x - 2.0, y - 2.0, 5.0, 5.0, rgb | ((glow * 70.0) as u32) << 24);
            c.fill(x, y, 1.5, 1.5, rgb | ((90.0 + glow * 165.0) as u32) << 24);
        }
    }
}

/// Мерцающие звёзды по краям экрана.
pub fn stars(c: &mut Canvas, count: u32, time: f32, w: f32, h: f32) {
    for i in 0..count {
        let seed = i as f32 * 12.9898;
        let rand = |k: f32| ((seed + k).sin() * 43758.547).rem_euclid(1.0);
        let (x, y) = (rand(1.0) * w, rand(2.0) * h * 0.45);
        let glow = (time * (1.0 + rand(3.0) * 2.0) + seed).sin().max(0.0);
        let color = c.accent | ((glow * 200.0) as u32) << 24;
        c.fill(x - 1.0, y, 3.0, 1.0, color);
        c.fill(x, y - 1.0, 1.0, 3.0, color);
    }
}

/// Маленький график в карточке 90x34.
pub fn graph(c: &mut Canvas, x: f32, y: f32, values: &[f32], label: &str) {
    c.card(x, y, 90.0, 34.0);
    let ink = c.ink;
    c.text(x + 4.0, y + 4.0, label, ink);
    let top = values.iter().copied().fold(1.0, f32::max);
    let accent = 0xFF00_0000 | c.accent;
    let step = 82.0 / values.len().max(2) as f32;
    let point = |i: usize| (x + 4.0 + i as f32 * step, y + 31.0 - values[i] / top * 16.0);
    for i in 1..values.len() {
        line(c, point(i - 1), point(i), 1.0, accent);
    }
}
