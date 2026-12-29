//! Набор 0.13: украшения вокруг игрока, эффекты в мире и на экране.
use crate::{
    config::{Config, Module},
    draw::Canvas,
    effects::{Camera, line, quad},
    options,
};
use std::f64::consts::{PI, TAU};

type P = [f64; 3];

/// Рисует функцию, если включена, цветом из настроек и с плавным появлением.
fn each(c: &mut Canvas, cfg: &Config, m: Module, time: f32, draw: impl FnOnce(&mut Canvas, u32)) {
    if !cfg.is_on(m) {
        return;
    }
    let rgb = options::rgb(cfg.opt(m, "color"), c.accent, time);
    let mark = c.out.len();
    draw(c, rgb);
    c.fade(mark, cfg.level(m), 0.0, 0.0);
}

/// Псевдослучайное 0..1, постоянное для пары чисел.
fn rand(i: u32, k: u32) -> f64 {
    ((f64::from(i) * 12.9898 + f64::from(k) * 78.233).sin() * 43758.5453).rem_euclid(1.0)
}

fn seg(c: &mut Canvas, camera: &Camera, a: P, b: P, width: f32, argb: u32) {
    if let Some((a, b)) = camera.segment(a, b) {
        line(c, a, b, width, argb);
    }
}

fn path(c: &mut Canvas, camera: &Camera, points: &[P], width: f32, argb: u32) {
    for pair in points.windows(2) {
        seg(c, camera, pair[0], pair[1], width, argb);
    }
}

fn face(c: &mut Canvas, camera: &Camera, p: [P; 4], argb: u32) {
    if let [Some(a), Some(b), Some(d), Some(e)] = p.map(|p| camera.seen(p)) {
        quad(c, [a, b, d, e], argb);
    }
}

fn dot(c: &mut Canvas, camera: &Camera, at: P, size: f32, argb: u32) {
    if let Some((x, y)) = camera.seen(at) {
        c.fill(x - size / 2.0, y - size / 2.0, size, size, argb);
    }
}

fn circle(c: &mut Canvas, camera: &Camera, o: P, r: f64, parts: u32, turn: f64, width: f32, argb: u32) {
    let at = |i: u32| {
        let a = f64::from(i) * TAU / f64::from(parts) + turn;
        [o[0] + a.cos() * r, o[1], o[2] + a.sin() * r]
    };
    for i in 0..parts {
        seg(c, camera, at(i), at(i + 1), width, argb);
    }
}

/// Украшения на игроке. Почти все видны в F5, кроме того что под ногами.
#[allow(clippy::too_many_arguments)]
pub fn body(
    c: &mut Canvas,
    cfg: &Config,
    camera: &Camera,
    feet: P,
    eye: f64,
    yaw: f32,
    third: bool,
    speed: f64,
    time: f32,
) {
    let t = f64::from(time);
    let (sy, cy) = f64::from(yaw).to_radians().sin_cos();
    // Точка относительно тела: вправо, вверх, назад.
    let rel = |r: f64, u: f64, b: f64| {
        [feet[0] - cy * r + sy * b, feet[1] + u, feet[2] - sy * r - cy * b]
    };
    if third {
        each(c, cfg, Module::Crown, time, |c, rgb| {
            let at = |i: u32, up: f64| {
                let a = f64::from(i) * TAU / 10.0 + t * 0.6;
                [feet[0] + a.cos() * 0.3, feet[1] + eye + 0.27 + up, feet[2] + a.sin() * 0.3]
            };
            for i in 0..10 {
                let tall = |i: u32| if i % 2 == 0 { 0.2 } else { 0.07 };
                face(c, camera, [at(i, 0.0), at(i + 1, 0.0), at(i + 1, tall(i + 1)), at(i, tall(i))], rgb | 0x9000_0000);
                seg(c, camera, at(i, tall(i)), at(i + 1, tall(i + 1)), 1.5, rgb | 0xFF00_0000);
            }
        });
        each(c, cfg, Module::Horns, time, |c, rgb| {
            for side in [-1.0, 1.0] {
                let tip = rel(side * 0.34, eye + 0.52, -0.05);
                let mid = rel(side * 0.32, eye + 0.33, 0.0);
                face(c, camera, [rel(side * 0.13, eye + 0.24, 0.0), mid, tip, rel(side * 0.2, eye + 0.3, 0.0)], rgb | 0xC000_0000);
                path(c, camera, &[rel(side * 0.13, eye + 0.24, 0.0), mid, tip], 2.0, rgb | 0xFF00_0000);
            }
        });
        each(c, cfg, Module::Tail, time, |c, rgb| {
            let points: Vec<P> = (0..9)
                .map(|i| {
                    let k = f64::from(i) / 8.0;
                    rel((t * 2.0 + k * 3.0).sin() * 0.25 * k, 0.75 - (k * PI).sin() * 0.35 + k * 0.15, 0.15 + k * 0.85)
                })
                .collect();
            path(c, camera, &points, 2.5, rgb | 0xF000_0000);
            dot(c, camera, points[8], 5.0, rgb | 0xFF00_0000);
        });
        each(c, cfg, Module::Cape, time, |c, rgb| {
            // Чем быстрее бежишь, тем сильнее плащ летит назад.
            let lift = (speed / 6.0).min(1.0);
            let row = |i: u32| {
                let k = f64::from(i) / 6.0;
                let wave = (t * 6.0 - k * 4.0).sin() * 0.06 * k;
                let back = 0.18 + k * (0.1 + lift * 0.6) + wave;
                let up = eye - 0.22 - k * (1.0 - lift * 0.45);
                [rel(-0.25 - k * 0.08, up, back), rel(0.25 + k * 0.08, up, back)]
            };
            for i in 0..6 {
                let (a, b) = (row(i), row(i + 1));
                face(c, camera, [a[0], a[1], b[1], b[0]], rgb | ((0xB0 - i * 10) << 24));
                seg(c, camera, a[0], b[0], 1.0, rgb | 0xFF00_0000);
                seg(c, camera, a[1], b[1], 1.0, rgb | 0xFF00_0000);
            }
        });
        each(c, cfg, Module::BackSwords, time, |c, rgb| {
            for side in [-1.0, 1.0] {
                let hilt = rel(side * 0.4, eye + 0.15, 0.22);
                let guard = rel(side * 0.26, eye - 0.08, 0.23);
                let tip = rel(-side * 0.35, eye - 1.1, 0.24);
                seg(c, camera, hilt, guard, 2.5, 0xFF8A_5A30);
                seg(c, camera, guard, tip, 3.0, rgb | 0xF000_0000);
                seg(c, camera, rel(side * 0.2, eye - 0.02, 0.23), rel(side * 0.32, eye - 0.14, 0.23), 2.0, 0xFFE0_B040);
            }
        });
        each(c, cfg, Module::StarCrown, time, |c, rgb| {
            for i in 0..5 {
                let a = f64::from(i) * TAU / 5.0 + t * 1.5;
                let at = [feet[0] + a.cos() * 0.45, feet[1] + eye + 0.4 + (t * 3.0 + a).sin() * 0.04, feet[2] + a.sin() * 0.45];
                if let Some((x, y)) = camera.seen(at) {
                    c.fill(x - 3.0, y, 7.0, 1.0, rgb | 0xFF00_0000);
                    c.fill(x, y - 3.0, 1.0, 7.0, rgb | 0xFF00_0000);
                    c.fill(x - 1.0, y - 1.0, 3.0, 3.0, rgb | 0x8000_0000);
                }
            }
        });
    }
    each(c, cfg, Module::Saturn, time, |c, rgb| {
        let at = |i: u32, r: f64| {
            let a = f64::from(i) * TAU / 24.0;
            [feet[0] + a.cos() * r, feet[1] + 0.9 + (a + t).sin() * 0.25 * r, feet[2] + a.sin() * r]
        };
        for i in 0..24 {
            face(c, camera, [at(i, 0.8), at(i + 1, 0.8), at(i + 1, 1.05), at(i, 1.05)], rgb | 0x5000_0000);
            seg(c, camera, at(i, 1.05), at(i + 1, 1.05), 1.0, rgb | 0xE000_0000);
        }
    });
    each(c, cfg, Module::Shield, time, |c, rgb| {
        for level in 0..5 {
            let a = (f64::from(level) - 2.0) * 0.5;
            let y = feet[1] + 0.95 + a.sin() * 1.1;
            circle(c, camera, [feet[0], y, feet[2]], a.cos() * 1.1, 16, t, 1.0, rgb | 0x7000_0000);
        }
    });
    each(c, cfg, Module::Pillar, time, |c, rgb| {
        for i in 0..8 {
            let a = f64::from(i) * TAU / 8.0 + t * 0.8;
            let (x, z) = (feet[0] + a.cos() * 0.9, feet[2] + a.sin() * 0.9);
            for k in 0..4 {
                let y = |k: u32| feet[1] + f64::from(k) * 0.7;
                seg(c, camera, [x, y(k), z], [x, y(k + 1), z], 2.0, rgb | ((200 - k * 50) << 24));
            }
        }
    });
    each(c, cfg, Module::Tornado, time, |c, rgb| {
        for i in 0..48 {
            let k = (rand(i, 1) + t * 0.4).fract();
            let r = 0.35 + k * 0.9;
            let a = rand(i, 2) * TAU + t * 5.0;
            let at = |a: f64| [feet[0] + a.cos() * r, feet[1] + k * 2.2, feet[2] + a.sin() * r];
            seg(c, camera, at(a), at(a + 0.35), 1.5, rgb | ((((k * PI).sin() * 220.0) as u32) << 24));
        }
    });
    each(c, cfg, Module::Pentagram, time, |c, rgb| {
        let o = [feet[0], feet[1] + 0.03, feet[2]];
        let at = |i: u32| {
            let a = f64::from(i) * TAU * 2.0 / 5.0 + t * 0.7;
            [o[0] + a.cos() * 1.1, o[1], o[2] + a.sin() * 1.1]
        };
        for i in 0..5 {
            seg(c, camera, at(i), at(i + 1), 2.0, rgb | 0xE000_0000);
        }
        circle(c, camera, o, 1.1, 24, 0.0, 1.5, rgb | 0xA000_0000);
    });
    each(c, cfg, Module::Sonar, time, |c, rgb| {
        for i in 0..3 {
            let k = (time * 0.5 + i as f32 / 3.0).fract();
            let alpha = ((1.0 - k) * 200.0) as u32;
            circle(c, camera, [feet[0], feet[1] + 0.04, feet[2]], f64::from(k) * 4.0, 28, 0.0, 1.5, rgb | alpha << 24);
        }
    });
    each(c, cfg, Module::Shadow, time, |c, rgb| {
        for (r, alpha) in [(0.75, 0x28u32), (0.55, 0x40), (0.35, 0x60)] {
            let at = |i: u32| {
                let a = f64::from(i) * TAU / 16.0;
                [feet[0] + a.cos() * r, feet[1] + 0.02, feet[2] + a.sin() * r]
            };
            for i in 0..8 {
                face(c, camera, [at(i * 2), at(i * 2 + 1), at(i * 2 + 2), [feet[0], feet[1] + 0.02, feet[2]]], rgb | alpha << 24);
            }
        }
    });
    if speed > 0.5 {
        each(c, cfg, Module::Sparks, time, |c, rgb| {
            for i in 0..16 {
                let k = (rand(i, 3) + t * 2.0).fract();
                let side = rand(i, 4) - 0.5;
                let back = 0.1 + k * 0.8;
                let up = (k * PI).sin() * rand(i, 5) * 0.6;
                seg(c, camera, rel(side, up + 0.05, back), rel(side * 1.2, up, back + 0.12), 1.5, rgb | ((((1.0 - k) * 255.0) as u32) << 24));
            }
        });
    }
}

/// Эффекты в мире вокруг игрока.
pub fn world(c: &mut Canvas, cfg: &Config, camera: &Camera, feet: P, time: f32) {
    let t = f64::from(time);
    // Точка в ящике 16x16 вокруг игрока, не ездит за ним.
    let spot = |i: u32, x: f64, z: f64| {
        let wrap = |base: f64, centre: f64| (base - centre + 8.0).rem_euclid(16.0) - 8.0 + centre;
        [wrap(rand(i, 6) * 16.0 + x, feet[0]), wrap(rand(i, 7) * 16.0 + z, feet[2])]
    };
    let ground = feet[1].floor();
    each(c, cfg, Module::Butterflies, time, |c, rgb| {
        for i in 0..10 {
            let s = f64::from(i);
            let [x, z] = spot(i, (t * 0.6 + s).sin() * 2.0, (t * 0.5 + s * 2.0).cos() * 2.0);
            let y = ground + 1.0 + rand(i, 8) * 1.5 + (t * 2.0 + s).sin() * 0.3;
            let flap = (t * 14.0 + s).sin() * 0.14;
            for side in [-1.0, 1.0] {
                face(c, camera, [[x, y, z], [x + side * 0.18, y + 0.1 + flap, z - 0.08], [x + side * 0.22, y + flap, z], [x + side * 0.14, y - 0.06 + flap, z + 0.08]], rgb | 0xD000_0000);
            }
        }
    });
    each(c, cfg, Module::Grid, time, |c, rgb| {
        let (ox, oz) = (feet[0].floor(), feet[2].floor());
        for i in -6..=7 {
            let k = f64::from(i);
            let alpha = ((150.0 - (k - 0.5).abs() * 20.0).max(20.0) as u32) << 24;
            // По блоку за раз, чтобы линия не пропадала у ближней плоскости.
            for j in -6..7 {
                let j = f64::from(j);
                seg(c, camera, [ox + k, ground + 0.02, oz + j], [ox + k, ground + 0.02, oz + j + 1.0], 1.0, rgb | alpha);
                seg(c, camera, [ox + j, ground + 0.02, oz + k], [ox + j + 1.0, ground + 0.02, oz + k], 1.0, rgb | alpha);
            }
        }
    });
    each(c, cfg, Module::Lanterns, time, |c, rgb| {
        for i in 0..18 {
            let k = (rand(i, 9) + t * 0.04).fract();
            let [x, z] = spot(i, (t * 0.3 + f64::from(i)).sin(), 0.0);
            let y = ground + 0.5 + k * 9.0;
            let alpha = ((k * PI).sin() * 230.0) as u32;
            face(c, camera, [[x - 0.14, y, z], [x + 0.14, y, z], [x + 0.18, y + 0.34, z], [x - 0.18, y + 0.34, z]], rgb | alpha << 24);
            dot(c, camera, [x, y + 0.08, z], 3.0, 0x00FF_F2B0 | alpha << 24);
        }
    });
    each(c, cfg, Module::Embers, time, |c, rgb| {
        for i in 0..60 {
            let k = (rand(i, 10) + t * (0.2 + rand(i, 11) * 0.3)).fract();
            let [x, z] = spot(i, (t * 2.0 + f64::from(i)).sin() * 0.2, 0.0);
            dot(c, camera, [x, ground + k * 4.0, z], 2.0, rgb | ((((1.0 - k) * 255.0) as u32) << 24));
        }
    });
    each(c, cfg, Module::Leaves, time, |c, rgb| {
        for i in 0..40 {
            let k = (rand(i, 12) + t * 0.12).fract();
            let spin = t * 3.0 + f64::from(i);
            let [x, z] = spot(i, spin.sin() * 0.35 + k, 0.0);
            let y = ground + 6.0 - k * 6.0;
            let (a, b) = (spin.cos() * 0.11, spin.sin() * 0.07);
            face(c, camera, [[x - a, y, z], [x, y + b, z - 0.06], [x + a, y, z], [x, y - b, z + 0.06]], rgb | 0xD000_0000);
        }
    });
    each(c, cfg, Module::CompassRing, time, |c, rgb| {
        let y = feet[1] + 0.05;
        circle(c, camera, [feet[0], y, feet[2]], 2.0, 32, 0.0, 1.0, rgb | 0x9000_0000);
        for (name, dx, dz) in [("N", 0.0, -2.3), ("S", 0.0, 2.3), ("E", 2.3, 0.0), ("W", -2.3, 0.0)] {
            if let Some((x, y)) = camera.seen([feet[0] + dx, y, feet[2] + dz]) {
                let color = if name == "N" { 0xFFFF_5050 } else { rgb | 0xFF00_0000 };
                c.text(x - 3.0, y - 4.0, name, color);
            }
        }
    });
}

/// Эффекты прямо на экране.
pub fn screen(c: &mut Canvas, cfg: &Config, speed: f64, time: f32, w: f32, h: f32) {
    let t = f64::from(time);
    let at = |i: u32, k: u32| rand(i, k) as f32;
    each(c, cfg, Module::Meteors, time, |c, rgb| {
        for i in 0..4 {
            let cycle = time * 0.35 + at(i, 13) * 4.0;
            let k = cycle.fract() * 3.0;
            if k < 1.0 {
                let start = at(i + cycle as u32 * 7, 14) * w;
                let x = start - k * w * 0.3;
                let y = k * h * 0.35;
                for n in 0..6u32 {
                    let step = n as f32 * 6.0;
                    let alpha = ((1.0 - k) * 255.0) as u32 * (6 - n) / 6;
                    line(c, (x + step, y - step * 0.6), (x + step + 6.0, y - step * 0.6 - 3.6), 2.0 - n as f32 * 0.25, rgb | alpha << 24);
                }
            }
        }
    });
    each(c, cfg, Module::Fireworks, time, |c, rgb| {
        for i in 0..3 {
            let cycle = time * 0.5 + i as f32 / 3.0;
            let k = cycle.fract();
            let n = cycle as u32 * 3 + i;
            let (x, y) = (w * (0.15 + at(n, 15) * 0.7), h * (0.1 + at(n, 16) * 0.25));
            let color = if i == 0 { rgb } else { options::rainbow(time + i as f32 * 2.0 + at(n, 17) * 6.0) };
            let alpha = ((1.0 - k) * 255.0) as u32;
            for ray in 0..14 {
                let (sin, cos) = (ray as f32 * std::f32::consts::TAU / 14.0).sin_cos();
                let r = k.sqrt() * h * 0.14;
                c.fill(x + cos * r, y + sin * r + k * k * 20.0, 2.0, 2.0, color | alpha << 24);
                c.fill(x + cos * r * 0.6, y + sin * r * 0.6 + k * k * 20.0, 1.0, 1.0, color | alpha << 24);
            }
        }
    });
    each(c, cfg, Module::Scanlines, time, |c, rgb| {
        let mut y = 0.0;
        while y < h {
            c.fill(0.0, y, w, 1.0, 0x1800_0000);
            y += 4.0;
        }
        let sweep = (time * 0.25).fract() * h;
        c.fill(0.0, sweep, w, 6.0, rgb | 0x1800_0000);
    });
    each(c, cfg, Module::Frost, time, |c, rgb| {
        for i in 0..90 {
            let along = at(i, 18);
            let len = 4.0 + at(i, 19) * 22.0;
            let (x, y, dx, dy) = match i % 4 {
                0 => (along * w, 0.0, 0.4, 1.0),
                1 => (along * w, h, -0.4, -1.0),
                2 => (0.0, along * h, 1.0, 0.4),
                _ => (w, along * h, -1.0, -0.4),
            };
            let tip = (x + dx * len, y + dy * len);
            line(c, (x, y), tip, 2.0, rgb | 0x6000_0000);
            line(c, (x + dx * len * 0.5, y + dy * len * 0.5), (tip.0 + dy * 6.0, tip.1 + dx * 6.0), 1.0, rgb | 0x4000_0000);
        }
    });
    each(c, cfg, Module::Grain, time, |c, rgb| {
        let frame = (time * 20.0) as u32;
        for i in 0..180 {
            let n = i + frame.wrapping_mul(181) % 100_000;
            c.fill(at(n, 20) * w, at(n, 21) * h, 1.0, 1.0, rgb | 0x5000_0000);
        }
    });
    each(c, cfg, Module::ScreenDrops, time, |c, rgb| {
        for i in 0..26 {
            let k = (at(i, 22) + time * (0.08 + at(i, 23) * 0.12)).fract();
            let (x, y) = (at(i, 24) * w, k * h);
            let size = 2.0 + at(i, 25) * 3.0;
            c.fill(x, y - size * 3.0, 1.0, size * 3.0, rgb | 0x2800_0000);
            c.fill(x - size / 2.0 + 0.5, y, size, size, rgb | 0x5000_0000);
            c.fill(x - size / 2.0 + 1.5, y + 1.0, 1.0, 1.0, 0xB0FF_FFFF);
        }
    });
    each(c, cfg, Module::Corners, time, |c, rgb| {
        let len = 26.0 + (time * 2.0).sin() * 6.0;
        let color = rgb | 0xE000_0000;
        for (x, sx) in [(4.0, 1.0), (w - 4.0, -1.0)] {
            for (y, sy) in [(4.0, 1.0), (h - 4.0, -1.0)] {
                line(c, (x, y), (x + len * sx, y), 2.0, color);
                line(c, (x, y), (x, y + len * sy), 2.0, color);
            }
        }
    });
    each(c, cfg, Module::Warp, time, |c, rgb| {
        // Быстрее бежишь — быстрее звёзды.
        let rate = 0.35 + (speed as f32 / 12.0).min(1.0) * 0.8;
        let far = w.hypot(h) / 2.0;
        for i in 0..60 {
            let k = (at(i, 26) + time * rate).fract();
            let (sin, cos) = (at(i, 27) * std::f32::consts::TAU).sin_cos();
            let r = far * (0.35 + k * k * 0.75);
            let tail = 2.0 + k * 14.0;
            line(c, (w / 2.0 + cos * r, h / 2.0 + sin * r), (w / 2.0 + cos * (r + tail), h / 2.0 + sin * (r + tail)), 1.0, rgb | (((k * 220.0) as u32) << 24));
        }
    });
    each(c, cfg, Module::Waves, time, |c, rgb| {
        let step = w / 40.0;
        for (layer, alpha) in [(0u32, 0x60u32), (1, 0x40), (2, 0x28)] {
            let k = f64::from(layer);
            let y = |i: u32| h - 10.0 - layer as f32 * 5.0 + (f64::from(i) * 0.35 + t * (2.0 - k * 0.5) + k * 2.0).sin() as f32 * 5.0;
            for i in 0..40 {
                let x = i as f32 * step;
                quad(c, [(x, y(i)), (x + step, y(i + 1)), (x + step, h), (x, h)], rgb | alpha << 24);
            }
        }
    });
    each(c, cfg, Module::Equalizer, time, |c, rgb| {
        let power = 0.4 + (speed as f32 / 10.0).min(0.6);
        for i in 0..24 {
            let a = f64::from(i);
            let level = ((t * 6.0 + a * 1.7).sin() * (t * 3.1 + a * 0.6).sin()).abs() as f32;
            let tall = 2.0 + level * 22.0 * power;
            let x = w / 2.0 - 96.0 + i as f32 * 8.0;
            c.fill(x, h - 58.0 - tall, 5.0, tall, rgb | 0xA000_0000);
            c.fill(x, h - 60.0 - tall, 5.0, 1.0, rgb | 0xFF00_0000);
        }
    });
}
