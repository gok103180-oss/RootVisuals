//! Метки на блоках: хранятся отдельно от конфигов.
use crate::{
    draw::Canvas,
    effects::{self, Camera},
    options,
};
use horizon_mod_sdk::{render, storage};

const KEY: &str = "waypoints";
const MAX: usize = 8;

#[derive(Clone)]
pub struct Waypoint {
    pub block: [i32; 3],
    pub color: usize,
    pub dimension: String,
}

#[derive(Default)]
pub struct Waypoints {
    pub list: Vec<Waypoint>,
}

impl Waypoints {
    pub fn load() -> Waypoints {
        let text = storage::get(KEY).and_then(|b| String::from_utf8(b).ok()).unwrap_or_default();
        let list = text
            .lines()
            .filter_map(|line| {
                let mut p = line.split(' ');
                let mut number = || p.next()?.parse::<i32>().ok();
                let block = [number()?, number()?, number()?];
                let color = usize::try_from(number()?).ok()?;
                let dimension = p.next()?.to_string();
                Some(Waypoint { block, color, dimension })
            })
            .take(MAX)
            .collect();
        Waypoints { list }
    }

    fn save(&self) {
        let text: String = self
            .list
            .iter()
            .map(|w| {
                let [x, y, z] = w.block;
                format!("{x} {y} {z} {} {}\n", w.color, w.dimension)
            })
            .collect();
        let _ = storage::set(KEY, text.as_bytes());
    }

    /// Ставит метку на блок; повторно на тот же блок — убирает.
    pub fn toggle(&mut self, block: [i32; 3], color: usize, dimension: &str) -> String {
        if let Some(i) = self.list.iter().position(|w| w.block == block && w.dimension == dimension) {
            self.list.remove(i);
            self.save();
            return "Метка убрана".into();
        }
        if self.list.len() >= MAX {
            self.list.remove(0);
        }
        self.list.push(Waypoint { block, color, dimension: dimension.into() });
        self.save();
        let [x, y, z] = block;
        format!("Метка {x} {y} {z}")
    }

    pub fn remove_nearest(&mut self, at: [f64; 3], dimension: &str) {
        if let Some(i) = self.nearest(at, dimension) {
            self.list.remove(i);
            self.save();
        }
    }

    pub fn clear(&mut self) {
        self.list.clear();
        self.save();
    }

    pub fn nearest(&self, at: [f64; 3], dimension: &str) -> Option<usize> {
        (0..self.list.len())
            .filter(|i| self.list[*i].dimension == dimension)
            .min_by(|a, b| {
                distance(at, self.list[*a].block).total_cmp(&distance(at, self.list[*b].block))
            })
    }
}

pub fn centre(block: [i32; 3]) -> [f64; 3] {
    [0, 1, 2].map(|i| f64::from(block[i]) + 0.5)
}

pub fn distance(at: [f64; 3], block: [i32; 3]) -> f64 {
    let c = centre(block);
    (0..3).map(|i| (c[i] - at[i]).powi(2)).sum::<f64>().sqrt()
}

/// Залитый цветом блок, луч вверх и подпись.
#[allow(clippy::too_many_arguments)]
pub fn draw(
    c: &mut Canvas,
    camera: &Camera,
    list: &Waypoints,
    at: [f64; 3],
    dimension: &str,
    beam: bool,
    time: f32,
) {
    for (n, w) in list.list.iter().enumerate() {
        if w.dimension != dimension {
            continue;
        }
        let rgb = options::rgb(w.color, c.accent, time);
        effects::block_faces(c, camera, w.block, rgb | 0x6000_0000);
        effects::block_box(c, camera, w.block, 2.0, rgb | 0xFF00_0000);
        let mid = centre(w.block);
        if beam {
            let top = [mid[0], mid[1] + 64.0, mid[2]];
            let from = [mid[0], mid[1] + 0.5, mid[2]];
            if let Some((p, q)) = camera.segment(from, top) {
                effects::line(c, p, q, 4.0, rgb | 0x5000_0000);
                effects::line(c, p, q, 1.0, rgb | 0xE000_0000);
            }
        }
        if let Some((x, y)) = camera.project([mid[0], mid[1] + 1.2, mid[2]]) {
            let label = format!("#{} {:.0}m", n + 1, distance(at, w.block));
            let width = render::text_width(&label) + 6.0;
            let (back, ink) = (c.back, c.ink);
            c.fill(x - width / 2.0, y - 11.0, width, 11.0, back);
            c.fill(x - width / 2.0, y, width, 1.0, rgb | 0xFF00_0000);
            c.text(x - width / 2.0 + 3.0, y - 9.0, &label, ink);
        }
    }
}
