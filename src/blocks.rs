//! Память о блоках: модам виден только блок по взгляду, поэтому всё, на что
//! игрок смотрел, запоминается — из этого траектория знает про стены и пол.
use horizon_mod_sdk::game;
use std::collections::BTreeSet;

const LIMIT: usize = 6000;

#[derive(Default)]
pub struct Blocks {
    solid: BTreeSet<[i32; 3]>,
    dimension: String,
}

fn cell(p: [f64; 3]) -> [i32; 3] {
    p.map(|v| v.floor() as i32)
}

/// Сквозь эти блоки снаряды пролетают.
fn passable(name: &str) -> bool {
    let name = name.rsplit(':').next().unwrap_or("");
    matches!(name, "short_grass" | "tall_grass" | "fern" | "large_fern" | "dead_bush" | "snow" | "vine")
        || ["torch", "flower", "sapling", "mushroom", "rail", "button", "sign", "tulip", "poppy", "dandelion"]
            .iter()
            .any(|part| name.ends_with(part))
}

impl Blocks {
    /// Раз в кадр: запоминает блок под прицелом и блок под ногами.
    pub fn observe(&mut self, eye_height: f64) {
        let Some(p) = game::get_player() else { return };
        if p.dimension != self.dimension {
            self.solid.clear();
            self.dimension = p.dimension.clone();
        }
        if self.solid.len() > LIMIT {
            let here = cell([p.x, p.y, p.z]);
            self.solid.retain(|b| (b[0] - here[0]).abs() < 32 && (b[2] - here[2]).abs() < 32);
            if self.solid.len() > LIMIT {
                self.solid.clear();
            }
        }
        let Some(hit) = game::raycast(128.0) else { return };
        let block = [hit.block_x, hit.block_y, hit.block_z];
        // Всё, сквозь что прошёл взгляд, уже не твёрдое (сломали).
        let eye = [p.x, p.y + eye_height, p.z];
        let to = [hit.x, hit.y, hit.z];
        let length = (0..3).map(|i| (to[i] - eye[i]).powi(2)).sum::<f64>().sqrt();
        let mut walked = 0.0;
        while walked < length - 0.3 {
            let at = cell([0, 1, 2].map(|i| eye[i] + (to[i] - eye[i]) * walked / length));
            if at != block {
                self.solid.remove(&at);
            }
            walked += 0.4;
        }
        if passable(&hit.block) {
            self.solid.remove(&block);
        } else {
            self.solid.insert(block);
        }
    }

    /// Первое столкновение отрезка с известным блоком: точка, ось грани, блок.
    pub fn hit(&self, from: [f64; 3], to: [f64; 3]) -> Option<([f64; 3], usize, [i32; 3])> {
        let length = (0..3).map(|i| (to[i] - from[i]).powi(2)).sum::<f64>().sqrt();
        let steps = (length / 0.1).ceil().max(1.0) as u32;
        let mut before = cell(from);
        for i in 1..=steps {
            let t = f64::from(i) / f64::from(steps);
            let p = [0, 1, 2].map(|k| from[k] + (to[k] - from[k]) * t);
            let now = cell(p);
            if now != before && self.solid.contains(&now) {
                let axis = (0..3).find(|k| now[*k] != before[*k]).unwrap_or(1);
                return Some((p, axis, now));
            }
            before = now;
        }
        None
    }
}
