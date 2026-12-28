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
    let mark = c.out.len();
    if third && cfg.is_on(Module::ChinaHat) {
        hat(c, cfg, camera, up(eye + 0.14), time);
    }
    c.fade(mark, cfg.level(Module::ChinaHat), 0.0, 0.0);
    let mark = c.out.len();
    if third && cfg.is_on(Module::Halo) {
        let rgb = color(c, cfg, Module::Halo, time);
        let bob = f64::from((time * 2.0).sin()) * 0.025;
        // Макушка модели на 0.25 выше глаз.
        let centre = up(eye + 0.36 + bob);
        halo(c, camera, centre, rgb, time);
    }
    c.fade(mark, cfg.level(Module::Halo), 0.0, 0.0);
    let mark = c.out.len();
    if third && cfg.is_on(Module::Wings) {
        wings(c, cfg, camera, up(eye - 0.3), yaw, time);
    }
    c.fade(mark, cfg.level(Module::Wings), 0.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::AuraRings) {
        let rgb = color(c, cfg, Module::AuraRings, time);
        for i in 0..3 {
            let t = (time * 0.6 + i as f32 / 3.0).fract();
            let alpha = ((std::f32::consts::PI * t).sin() * 220.0) as u32;
            ring(c, camera, up(f64::from(t) * 1.8), 0.7, 20, 1.5, rgb | alpha << 24);
        }
    }
    c.fade(mark, cfg.level(Module::AuraRings), 0.0, 0.0);
    let mark = c.out.len();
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
    c.fade(mark, cfg.level(Module::Spiral), 0.0, 0.0);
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

/// Свой хитбокс и силуэты позади на бегу.
pub fn boxes(c: &mut Canvas, cfg: &Config, camera: &Camera, feet: [f64; 3], ghosts: &[[f64; 3]], third: bool, time: f32) {
    let draw = |c: &mut Canvas, at: [f64; 3], argb: u32| {
        let corner = |i: usize| {
            [
                at[0] + if i & 1 == 0 { -0.3 } else { 0.3 },
                at[1] + if i & 2 == 0 { 0.0 } else { 1.8 },
                at[2] + if i & 4 == 0 { -0.3 } else { 0.3 },
            ]
        };
        for i in 0..8 {
            for bit in [1, 2, 4] {
                if i & bit == 0
                    && let Some((a, b)) = camera.segment(corner(i), corner(i | bit))
                {
                    line(c, a, b, 1.0, argb);
                }
            }
        }
    };
    let mark = c.out.len();
    if third && cfg.is_on(Module::Hitbox) {
        let rgb = color(c, cfg, Module::Hitbox, time);
        draw(c, feet, 0xFF00_0000 | rgb);
    }
    c.fade(mark, cfg.level(Module::Hitbox), 0.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::Afterimage) {
        let rgb = color(c, cfg, Module::Afterimage, time);
        let count = ghosts.len();
        for (i, at) in ghosts.iter().enumerate() {
            if (at[0] - feet[0]).hypot(at[2] - feet[2]) > 0.6 {
                draw(c, *at, rgb | ((200 * (i + 1) / count) as u32) << 24);
            }
        }
    }
    c.fade(mark, cfg.level(Module::Afterimage), 0.0, 0.0);
}

/// Круг удара, стрелка взгляда, точка прицела и пройденный путь.
pub fn ground(
    c: &mut Canvas,
    cfg: &Config,
    camera: &Camera,
    feet: [f64; 3],
    yaw: f32,
    aim: Option<[f64; 3]>,
    crumbs: &[[f64; 3]],
    time: f32,
) {
    let segment = |c: &mut Canvas, a: [f64; 3], b: [f64; 3], width: f32, argb: u32| {
        if let Some((a, b)) = camera.segment(a, b) {
            line(c, a, b, width, argb);
        }
    };
    let mark = c.out.len();
    if cfg.is_on(Module::ReachCircle) {
        let rgb = color(c, cfg, Module::ReachCircle, time);
        ring(c, camera, [feet[0], feet[1] + 0.05, feet[2]], 3.0, 40, 1.5, rgb | 0xB000_0000);
    }
    c.fade(mark, cfg.level(Module::ReachCircle), 0.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::LookArrow) {
        let rgb = 0xE000_0000 | color(c, cfg, Module::LookArrow, time);
        let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
        // (вперёд, вбок)
        let at = |f: f64, s: f64| [feet[0] - sin * f + cos * s, feet[1] + 0.05, feet[2] + cos * f + sin * s];
        segment(c, at(0.8, 0.0), at(2.2, 0.0), 2.0, rgb);
        segment(c, at(2.2, 0.0), at(1.8, 0.3), 2.0, rgb);
        segment(c, at(2.2, 0.0), at(1.8, -0.3), 2.0, rgb);
    }
    c.fade(mark, cfg.level(Module::LookArrow), 0.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::AimPoint)
        && let Some(p) = aim
    {
        let rgb = 0xFF00_0000 | color(c, cfg, Module::AimPoint, time);
        for axis in 0..3 {
            let (mut a, mut b) = (p, p);
            a[axis] -= 0.15;
            b[axis] += 0.15;
            segment(c, a, b, 1.5, rgb);
        }
    }
    c.fade(mark, cfg.level(Module::AimPoint), 0.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::Breadcrumbs) {
        let rgb = color(c, cfg, Module::Breadcrumbs, time);
        for pair in crumbs.windows(2) {
            let [a, b] = [pair[0], pair[1]];
            // Разрыв после телепорта не соединяем.
            let near = (a[0] - b[0]).hypot(a[2] - b[2]) < 6.0;
            if near && (b[0] - feet[0]).hypot(b[2] - feet[2]) < 48.0 {
                segment(c, [a[0], a[1] + 0.15, a[2]], [b[0], b[1] + 0.15, b[2]], 2.0, rgb | 0xC000_0000);
            }
        }
    }
    c.fade(mark, cfg.level(Module::Breadcrumbs), 0.0, 0.0);
}

/// Дождь, лепестки и пузыри вокруг игрока.
pub fn weather(c: &mut Canvas, cfg: &Config, camera: &Camera, at: [f64; 3], time: f32) {
    let t = f64::from(time);
    for (module, counts) in [
        (Module::Rain, [40, 80, 140]),
        (Module::Sakura, [20, 40, 80]),
        (Module::Bubbles, [15, 30, 60]),
    ] {
        if !cfg.is_on(module) {
            continue;
        }
        let mark = c.out.len();
        let rgb = color(c, cfg, module, time);
        for i in 0..counts[cfg.opt(module, "count")] {
            let seed = f64::from(i) * 9.417 + f64::from(module as u32);
            let rand = |k: f64| ((seed + k).sin() * 43758.5453).rem_euclid(1.0);
            let wrap = |base: f64, centre: f64| (base - centre + 8.0).rem_euclid(16.0) - 8.0 + centre;
            let (x, z) = (wrap(rand(1.0) * 16.0, at[0]), wrap(rand(3.0) * 16.0, at[2]));
            let y = |speed: f64| at[1] - 1.0 + (rand(2.0) * 7.0 + t * speed).rem_euclid(7.0);
            match module {
                Module::Rain => {
                    let y = y(-9.0);
                    if let Some((a, b)) = camera.segment([x, y, z], [x, y + 0.5, z]) {
                        line(c, a, b, 1.0, rgb | 0x9000_0000);
                    }
                }
                Module::Sakura => {
                    let sway = (t * 1.5 + seed).sin() * 0.4;
                    if let Some((px, py)) = camera.project([x + sway, y(-0.6), z]) {
                        let turn = (t * 3.0 + seed).sin().abs() as f32;
                        c.fill(px, py, 1.0 + turn * 2.0, 2.0, rgb | 0xD000_0000);
                    }
                }
                _ => {
                    if let Some((px, py)) = camera.project([x, y(0.8), z]) {
                        let argb = rgb | 0xB000_0000;
                        c.fill(px - 1.0, py - 2.0, 3.0, 1.0, argb);
                        c.fill(px - 1.0, py + 2.0, 3.0, 1.0, argb);
                        c.fill(px - 2.0, py - 1.0, 1.0, 3.0, argb);
                        c.fill(px + 2.0, py - 1.0, 1.0, 3.0, argb);
                    }
                }
            }
        }
        c.fade(mark, cfg.level(module), 0.0, 0.0);
    }
}

/// Сияние сверху и цифровой дождь по краям.
pub fn sky(c: &mut Canvas, cfg: &Config, time: f32, w: f32, h: f32) {
    let mark = c.out.len();
    if cfg.is_on(Module::Aurora) {
        let rgb = color(c, cfg, Module::Aurora, time);
        let step = w / 32.0;
        for i in 0..32 {
            let x = i as f32 * step;
            let wave = (time * 0.9 + i as f32 * 0.35).sin() + (time * 0.5 - i as f32 * 0.2).sin();
            let tall = 14.0 + wave * 6.0;
            for band in 0..3 {
                let part = tall / 3.0;
                c.fill(x, band as f32 * part, step, part, rgb | ((60 - band * 20) as u32) << 24);
            }
        }
    }
    c.fade(mark, cfg.level(Module::Aurora), 0.0, 0.0);
    let mark = c.out.len();
    if cfg.is_on(Module::Matrix) {
        let rgb = color(c, cfg, Module::Matrix, time);
        for column in 0..8 {
            let x = if column < 4 { 3.0 + column as f32 * 9.0 } else { w - 9.0 - (column - 4) as f32 * 9.0 };
            let speed = 40.0 + (column * 37 % 50) as f32;
            let head = (time * speed + column as f32 * 83.0) % (h + 60.0);
            for k in 0..6 {
                let y = head - k as f32 * 9.0;
                if y > -9.0 && y < h {
                    let digit = if (column + k + (time * 6.0) as usize) % 3 == 0 { "1" } else { "0" };
                    c.text(x, y, digit, rgb | ((230 - k * 35) as u32) << 24);
                }
            }
        }
    }
    c.fade(mark, cfg.level(Module::Matrix), 0.0, 0.0);
}

/// Шляпа: конус из долек разной яркости с ободком.
fn hat(c: &mut Canvas, cfg: &Config, camera: &Camera, centre: [f64; 3], time: f32) {
    let rgb = color(c, cfg, Module::ChinaHat, time);
    let r = [0.38, 0.5, 0.66][cfg.opt(Module::ChinaHat, "size")];
    let Some(top) = camera.project([centre[0], centre[1] + r * 0.55, centre[2]]) else { return };
    let rim = |i: i32| {
        let (sin, cos) = (f64::from(i) * TAU / 32.0).sin_cos();
        camera.project([centre[0] + cos * r, centre[1], centre[2] + sin * r])
    };
    for i in 0..32 {
        if let (Some(a), Some(b)) = (rim(i), rim(i + 1)) {
            // Свет бежит по кругу.
            let light = (f64::from(i) * TAU / 32.0 - f64::from(time) * 2.0).cos() * 0.5 + 0.5;
            let alpha = 60 + (light * 90.0) as u32;
            quad(c, [top, top, a, b], rgb | alpha << 24);
            line(c, a, b, 3.0, rgb | 0x5000_0000);
            line(c, a, b, 1.0, rgb | 0xFF00_0000);
        }
    }
}

/// Нимб: светящееся кольцо с бегущим бликом.
fn halo(c: &mut Canvas, camera: &Camera, centre: [f64; 3], rgb: u32, time: f32) {
    let point = |i: i32| {
        let (sin, cos) = (f64::from(i) * TAU / 28.0).sin_cos();
        camera.project([centre[0] + cos * 0.27, centre[1], centre[2] + sin * 0.27])
    };
    for i in 0..28 {
        if let (Some(a), Some(b)) = (point(i), point(i + 1)) {
            let shine = (f64::from(i) * TAU / 28.0 - f64::from(time) * 3.0).cos().max(0.0).powi(4);
            line(c, a, b, 6.0, rgb | 0x3000_0000);
            line(c, a, b, 2.5, rgb | 0xE000_0000);
            line(c, a, b, 1.0, 0x00FF_FFFF | ((90.0 + shine * 165.0) as u32) << 24);
        }
    }
}

/// Крылья из перьев: дуга-кость от лопаток, под ней перья двух слоёв.
fn wings(c: &mut Canvas, cfg: &Config, camera: &Camera, root: [f64; 3], yaw: f32, time: f32) {
    let rgb = color(c, cfg, Module::Wings, time);
    let k = [0.7, 0.9, 1.2][cfg.opt(Module::Wings, "size")];
    let (sin, cos) = f64::from(yaw).to_radians().sin_cos();
    // Взмах: крылья складываются назад и чуть поднимаются.
    let beat = f64::from((time * 2.6).sin());
    let fold = 0.5 + beat * 0.28;
    // Кость в плоскости крыла: (вбок, вверх), кривая Безье.
    let bone = |t: f64| {
        let u = 1.0 - t;
        let out = 2.0 * u * t * 0.55 + t * t * 1.3;
        let up = 2.0 * u * t * 0.75 + t * t * (0.2 + beat * 0.12);
        (out, up)
    };
    for side in [-1.0, 1.0] {
        let point = |(out, up): (f64, f64)| {
            let across = (0.08 + out * k * fold.cos()) * side;
            let back = 0.17 + out * k * fold.sin();
            camera.seen([
                root[0] + cos * across + sin * back,
                root[1] + up * k,
                root[2] + sin * across - cos * back,
            ])
        };
        // (число перьев, длина, непрозрачность): длинные снизу, короткие сверху.
        for (count, length, alpha) in [(11, 1.0, 0x78_u32), (9, 0.5, 0xC0)] {
            for j in 0..count {
                let t = f64::from(j) / f64::from(count - 1);
                // От «вниз» у спины до «вбок» на конце.
                let angle = -1.62 + t * t * 1.35;
                let long = length * (0.38 + 0.5 * t);
                let (dy, dx) = angle.sin_cos();
                let base = bone(t * 0.96);
                let tip = (base.0 + dx * long, base.1 + dy * long);
                let near = bone((t - 0.07).max(0.0));
                let wide = bone((t + 0.07).min(1.0));
                let mid = (wide.0 + dx * long * 0.65, wide.1 + dy * long * 0.65);
                if let (Some(a), Some(b), Some(m), Some(e)) =
                    (point(near), point(wide), point(mid), point(tip))
                {
                    // Чередование яркости отделяет перья друг от друга.
                    let shade = if j % 2 == 0 { alpha } else { alpha * 3 / 4 };
                    quad(c, [a, b, m, e], rgb | shade << 24);
                    line(c, m, e, 1.0, rgb | 0xF000_0000);
                }
            }
        }
        for i in 0..10 {
            let (a, b) = (bone(f64::from(i) / 10.0), bone(f64::from(i + 1) / 10.0));
            if let (Some(a), Some(b)) = (point(a), point(b)) {
                line(c, a, b, 5.0, rgb | 0x4000_0000);
                line(c, a, b, 2.0, rgb | 0xFF00_0000);
                line(c, a, b, 0.8, 0xD0FF_FFFF);
            }
        }
    }
}

/// Магический круг, кометы, сердечки и конфетти.
pub fn magic(c: &mut Canvas, cfg: &Config, camera: &Camera, feet: [f64; 3], time: f32) {
    let t = f64::from(time);
    let segment = |c: &mut Canvas, a: [f64; 3], b: [f64; 3], width: f32, argb: u32| {
        if let Some((a, b)) = camera.segment(a, b) {
            line(c, a, b, width, argb);
        }
    };
    if cfg.is_on(Module::RuneCircle) {
        let mark = c.out.len();
        let rgb = color(c, cfg, Module::RuneCircle, time);
        let y = feet[1] + 0.04;
        ring(c, camera, [feet[0], y, feet[2]], 1.4, 32, 1.5, rgb | 0xD000_0000);
        ring(c, camera, [feet[0], y, feet[2]], 1.15, 32, 1.0, rgb | 0x9000_0000);
        // Две звезды-треугольника крутятся навстречу.
        for (turn, shift) in [(t * 0.7, 0.0), (-t * 0.7, TAU / 6.0)] {
            let corner = |i: i32| {
                let (sin, cos) = (turn + shift + f64::from(i) * TAU / 3.0).sin_cos();
                [feet[0] + cos * 1.15, y, feet[2] + sin * 1.15]
            };
            for i in 0..3 {
                segment(c, corner(i), corner(i + 1), 1.0, rgb | 0xC000_0000);
            }
        }
        c.fade(mark, cfg.level(Module::RuneCircle), 0.0, 0.0);
    }
    if cfg.is_on(Module::Comets) {
        let mark = c.out.len();
        let rgb = color(c, cfg, Module::Comets, time);
        for comet in 0..2 {
            let point = |back: i32| {
                let a = t * 2.8 + f64::from(comet) * TAU / 2.0 - f64::from(back) * 0.13;
                [feet[0] + a.cos(), feet[1] + 1.0 + (a * 1.5).sin() * 0.7, feet[2] + a.sin()]
            };
            for i in 0..12 {
                let fade = (12 - i) as u32;
                segment(c, point(i), point(i + 1), fade as f32 * 0.35, rgb | (fade * 20) << 24);
            }
            if let Some((x, y)) = camera.project(point(0)) {
                c.fill(x - 1.5, y - 1.5, 3.0, 3.0, 0xFFFF_FFFF);
            }
        }
        c.fade(mark, cfg.level(Module::Comets), 0.0, 0.0);
    }
    if cfg.is_on(Module::Hearts) {
        let mark = c.out.len();
        let rgb = color(c, cfg, Module::Hearts, time);
        for i in 0..10 {
            let seed = f64::from(i) * 5.31;
            let life = (t * 0.45 + seed * 0.37).rem_euclid(1.0);
            let point = [
                feet[0] + (seed * 2.1).cos() * 1.1,
                feet[1] + life * 2.4,
                feet[2] + (seed * 2.1).sin() * 1.1,
            ];
            if let Some((x, y)) = camera.project(point) {
                let argb = rgb | (((1.0 - life) * 230.0) as u32) << 24;
                c.fill(x - 3.0, y - 2.0, 2.0, 2.0, argb);
                c.fill(x + 1.0, y - 2.0, 2.0, 2.0, argb);
                c.fill(x - 3.0, y, 6.0, 1.0, argb);
                c.fill(x - 2.0, y + 1.0, 4.0, 1.0, argb);
                c.fill(x - 1.0, y + 2.0, 2.0, 1.0, argb);
            }
        }
        c.fade(mark, cfg.level(Module::Hearts), 0.0, 0.0);
    }
}

/// Конфетти: `age` секунд с момента салюта из точки `from`.
pub fn confetti(c: &mut Canvas, camera: &Camera, from: [f64; 3], age: f32) {
    let t = f64::from(age);
    for i in 0..40 {
        let a = f64::from(i) * 2.399;
        let speed = 0.8 + f64::from(i % 5) * 0.35;
        let p = [
            from[0] + a.cos() * speed * t,
            from[1] + 0.2 + (2.5 + f64::from(i % 3)) * t - 3.5 * t * t,
            from[2] + a.sin() * speed * t,
        ];
        if let Some((x, y)) = camera.project(p) {
            let rgb = options::rainbow(i as f32 * 1.1);
            let alpha = ((1.0 - age / 1.6).clamp(0.0, 1.0) * 255.0) as u32;
            c.fill(x, y, 2.0, 3.0, rgb | alpha << 24);
        }
    }
}

/// Ломаная молния над точкой удара.
pub fn strike(c: &mut Canvas, camera: &Camera, at: [f64; 3], age: f32, rgb: u32) {
    let fade = ((1.0 - age / 0.35).clamp(0.0, 1.0) * 255.0) as u32;
    let point = |i: i32| {
        let k = f64::from(i);
        let jag = if i == 0 { 0.0 } else { 0.22 };
        [at[0] + (k * 12.9).sin() * jag, at[1] + k * 0.45, at[2] + (k * 7.7).cos() * jag]
    };
    for i in 0..8 {
        if let Some((a, b)) = camera.segment(point(i), point(i + 1)) {
            line(c, a, b, 5.0, rgb | (fade / 3) << 24);
            line(c, a, b, 1.5, 0x00FF_FFFF | fade << 24);
        }
    }
}

/// Радужная рамка и кольцо скорости у прицела.
pub fn frames(c: &mut Canvas, cfg: &Config, speed: f64, time: f32, w: f32, h: f32) {
    if cfg.is_on(Module::RainbowBorder) {
        let mark = c.out.len();
        // Каждая сторона режется на куски своего цвета.
        for i in 0..24 {
            let part = i as f32 / 24.0;
            let color = |side: f32| 0xE000_0000 | options::rainbow(time * 2.0 + (side + part) / 4.0 * 6.67);
            c.fill(part * w, 0.0, w / 24.0 + 0.5, 2.0, color(0.0));
            c.fill(w - 2.0, part * h, 2.0, h / 24.0 + 0.5, color(1.0));
            c.fill(w - (part + 1.0 / 24.0) * w, h - 2.0, w / 24.0 + 0.5, 2.0, color(2.0));
            c.fill(0.0, h - (part + 1.0 / 24.0) * h, 2.0, h / 24.0 + 0.5, color(3.0));
        }
        c.fade(mark, cfg.level(Module::RainbowBorder), 0.0, 0.0);
    }
    if cfg.is_on(Module::SpeedRing) {
        let mark = c.out.len();
        let rgb = color(c, cfg, Module::SpeedRing, time);
        let part = (speed / 8.0).clamp(0.0, 1.0) as f32;
        let at = |i: i32| {
            let angle = i as f32 / 32.0 * std::f32::consts::TAU - std::f32::consts::FRAC_PI_2;
            (w / 2.0 + angle.cos() * 14.0, h / 2.0 + angle.sin() * 14.0)
        };
        for i in 0..32 {
            let lit = (i as f32) < part * 32.0;
            line(c, at(i), at(i + 1), 1.5, rgb | if lit { 0xF000_0000 } else { 0x3000_0000 });
        }
        c.fade(mark, cfg.level(Module::SpeedRing), 0.0, 0.0);
    }
}
