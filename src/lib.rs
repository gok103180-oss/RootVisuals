//! RootVisuals: визуалы для Horizon Android 0.7.8.
mod anim;
mod blocks;
mod config;
mod draw;
mod effects;
mod extra;
mod features;
mod menu;
mod options;
mod visuals;
mod waypoints;

use config::{Config, Module};
use horizon_mod_sdk::{
    Mod, Registration, command, game,
    input::{self, Event},
    render::{self, Corner, FarTerrain, Minimap, Zoom},
};

const KEYS: [(&str, &str, &str); 12] = [
    ("view", "RootVisuals: follow F5", "key.keyboard.f5"),
    ("menu", "RootVisuals: menu", "key.keyboard.right.shift"),
    ("zoom", "RootVisuals: zoom", "key.keyboard.c"),
    ("wp", "RootVisuals: waypoint", "key.keyboard.b"),
    ("bind1", "RootVisuals: bind 1", "key.keyboard.r"),
    ("bind2", "RootVisuals: bind 2", "key.keyboard.g"),
    ("bind3", "RootVisuals: bind 3", "key.keyboard.h"),
    ("bind4", "RootVisuals: bind 4", "key.keyboard.j"),
    ("bind5", "RootVisuals: bind 5", "key.keyboard.k"),
    ("bind6", "RootVisuals: bind 6", "key.keyboard.n"),
    ("bind7", "RootVisuals: bind 7", "key.keyboard.v"),
    ("bind8", "RootVisuals: bind 8", "key.keyboard.x"),
];

#[derive(Default)]
pub struct RootVisuals {
    pub cfg: Config,
    pub menu: menu::Menu,
    /// Плавная позиция ног: игра отдаёт её только 20 раз в секунду.
    pub feet: [f64; 3],
    from: [f64; 3],
    to: [f64; 3],
    lerp: f32,
    /// Высота глаз и множитель FOV при беге, тоже плавные.
    pub eye: f64,
    pub fov_mod: f32,
    /// Изменение высоты за прошлый тик и был ли нажат прыжок с тех пор.
    last_dy: f64,
    jumped: bool,
    /// Уведомление и сколько секунд ему осталось.
    pub toast: (String, f32),
    night_applied: bool,
    /// Что уже выставлено командой времени и когда.
    time_set: Option<(u64, u64)>,
    time_denied: Option<u64>,
    pub zooming: bool,
    attack_was_down: bool,
    pub effects: effects::Effects,
    pub extra: extra::Extra,
    /// Расширение прицела после удара, 1..0.
    pub swing: f32,
    last_y: f64,
    grounded: bool,
    use_was_down: bool,
    /// Секунды, пока виден эффект клика.
    pub click_flash: f32,
    pub session: f32,
    /// Скорость, блоков в секунду.
    pub speed: f64,
    last_pos: Option<(f64, f64)>,
    last_tick: u64,
    drawn: bool,
    falling: bool,
    pub waypoints: waypoints::Waypoints,
    /// Скорость игрока, блоков за тик.
    pub velocity: [f64; 3],
    /// Высота текущего падения.
    pub fall: f64,
    peak: f64,
    pub stopwatch: f32,
    pub speed_history: Vec<f32>,
    pub fps_history: Vec<f32>,
    sample: f32,
    /// Блок под прицелом на прошлом кадре: (блок, дистанция, yaw, pitch).
    aim: Option<([i32; 3], f64, f32, f32)>,
    /// Увиденные блоки — для траектории.
    pub blocks: blocks::Blocks,
    /// Сколько секунд зажато использование.
    use_time: f32,
    pub crumbs: Vec<[f64; 3]>,
    pub ghosts: Vec<[f64; 3]>,
    ghost_wait: f32,
    pub max_speed: f64,
    rest: f32,
    pub anim: anim::Anim,
    /// Сколько секунд оптимизатор ещё держит лёгкий режим.
    lite: f32,
    /// Сколько секунд висит уведомление (для выезда).
    pub toast_age: f32,
    last_toast: String,
    /// Салют и молния: (точка, возраст).
    pub confetti: Option<([f64; 3], f32)>,
    pub strike: Option<([f64; 3], f32)>,
    /// Название выбранного предмета и сколько секунд показывать.
    pub popup: (String, f32),
    slot: Option<(u32, String)>,
    pub cps_history: Vec<f32>,
    pub trip: f64,
}

/// Что оптимизатор убирает с экрана.
const HEAVY: [Module; 17] = [
    Module::Rain, Module::Sakura, Module::Bubbles, Module::WorldParticles, Module::Fireflies,
    Module::Stars, Module::Matrix, Module::Aurora, Module::Afterimage, Module::Vignette,
    Module::Grid, Module::Embers, Module::Leaves, Module::Grain, Module::Frost,
    Module::Scanlines, Module::Warp,
];

impl RootVisuals {
    /// Сила выстрела из лука по времени натяжения; без натяжения — полная.
    pub fn bow_power(&self) -> f64 {
        if self.use_time <= 0.0 {
            return 1.0;
        }
        let f = f64::from(self.use_time);
        ((f * f + 2.0 * f) / 3.0).clamp(0.05, 1.0)
    }

    pub fn hidden(&self) -> &'static [Module] {
        if self.lite > 0.0 { &HEAVY } else { &[] }
    }

    fn optimize(&mut self, seconds: f32) {
        self.lite = (self.lite - seconds).max(0.0);
        if !self.cfg.is_on(Module::Optimizer) {
            self.lite = 0.0;
            return;
        }
        let limit = [30, 45, 60, 90][self.cfg.opt(Module::Optimizer, "below")];
        let slow = render::frame_stats().fps < limit;
        // Держим несколько секунд, чтобы эффекты не мигали.
        if self.cfg.opt(Module::Optimizer, "mode") == 1 || slow {
            self.lite = 6.0;
        }
    }

    pub fn notify(&mut self, text: String) {
        self.toast = (text, 2.5);
    }

    /// Всё, что надо поменять после изменения настроек.
    pub fn apply(&mut self) {
        self.cfg.save();
        // Миникарта и дальний ландшафт дорогие: оптимизатор «Always» их гасит.
        let full = !(self.cfg.is_on(Module::Optimizer) && self.cfg.opt(Module::Optimizer, "mode") == 1);
        render::set_minimap((full && self.cfg.is_on(Module::Minimap)).then(|| Minimap {
            corner: Corner::TopRight,
            size: [64.0, 80.0, 112.0][self.cfg.opt(Module::Minimap, "size")],
            blocks_per_pixel: 1.0,
            rotate: true,
            round: self.cfg.opt(Module::Minimap, "shape") == 1,
        }));
        render::set_far_terrain((full && self.cfg.is_on(Module::FarTerrain)).then(|| FarTerrain {
            distance: [64, 128, 256][self.cfg.opt(Module::FarTerrain, "distance")],
            reduced: true,
        }));
        if !self.cfg.is_on(Module::Zoom) {
            self.zooming = false;
        }
        self.update_zoom();
    }

    /// Метка на блок, на который смотришь.
    fn set_waypoint(&mut self) -> Result<String, String> {
        let p = game::get_player().ok_or("Зайди в мир")?;
        let hit = game::raycast(256.0).ok_or("Смотри на блок")?;
        let block = [hit.block_x, hit.block_y, hit.block_z];
        let color = self.cfg.opt(Module::Waypoint, "color");
        Ok(self.waypoints.toggle(block, color, &p.dimension))
    }

    /// Замечает поставленные и сломанные блоки по смене блока под прицелом:
    /// другого способа у модов нет.
    fn watch_blocks(&mut self, attack: bool, use_: bool) {
        let want_place = self.cfg.is_on(Module::PlaceEffect);
        let want_break = self.cfg.is_on(Module::BreakEffect);
        if !want_place && !want_break {
            self.aim = None;
            return;
        }
        let now = game::get_player().and_then(|p| {
            let hit = game::raycast(5.0)?;
            let d = ((hit.x - p.x).powi(2) + (hit.y - p.y - self.eye).powi(2) + (hit.z - p.z).powi(2))
                .sqrt();
            Some(([hit.block_x, hit.block_y, hit.block_z], d, p.yaw, p.pitch))
        });
        if let (Some((old, far, yaw, pitch)), Some((new, near, y2, p2))) = (self.aim, now)
            && old != new
            && (yaw - y2).abs() < 1.5
            && (pitch - p2).abs() < 1.5
        {
            let apart: i32 = (0..3).map(|i| (old[i] - new[i]).abs()).sum();
            if want_place && use_ && apart == 1 && near < far - 0.05 {
                self.effects.placed(new);
            }
            if want_break && attack && near > far + 0.05 {
                self.effects.broken(old);
            }
        }
        self.aim = now;
    }

    /// Ночное зрение выдаётся командой, поэтому нужны читы.
    fn night_vision(&mut self) {
        let want = self.cfg.is_on(Module::NightVision);
        if want != self.night_applied {
            let line = if want {
                "effect give @s minecraft:night_vision infinite 0 true"
            } else {
                "effect clear @s minecraft:night_vision"
            };
            command::run_quiet(&[line.to_string()]);
            self.night_applied = want;
        }
    }

    /// Время мира меняется командой. Если прав нет, больше не повторяем.
    fn time_changer(&mut self, tick: u64) {
        if !self.cfg.is_on(Module::TimeChanger) || self.cfg.opt(Module::TimeChanger, "mode") != 0 {
            self.time_set = None;
            self.time_denied = None;
            return;
        }
        let want = [0, 6000, 12500, 14000, 18000][self.cfg.opt(Module::TimeChanger, "time")];
        let Some(clock) = game::get_clock() else { return };
        if self.time_denied == Some(want) {
            return;
        }
        let drift = (clock.day_time % 24000 + 24000 - want) % 24000;
        match self.time_set {
            Some((set, at)) if set == want => {
                let since = tick.saturating_sub(at);
                // Через две секунды проверяем, сработала ли команда.
                if since == 40 && drift > 200 && drift < 23800 {
                    self.time_denied = Some(want);
                    self.notify("Time: нужны читы".into());
                } else if since > 40 && drift > 600 && drift < 23800 {
                    self.time_set = None;
                }
            }
            _ => {
                command::run_quiet(&[format!("time set {want}")]);
                self.time_set = Some((want, tick));
            }
        }
    }

    fn set_zoom(&mut self, on: bool) {
        self.zooming = on;
        self.update_zoom();
    }

    /// Пока открыто меню, камера почти стоит: взгляд двигает только курсор.
    fn update_zoom(&self) {
        let (factor, smooth, turn) = if self.menu.open {
            (1.001, false, menu::TURN)
        } else if self.zooming {
            (self.cfg.zoom(), true, 1.0 / self.cfg.zoom())
        } else {
            (1.0, false, 1.0)
        };
        render::set_zoom(Zoom {
            factor,
            smooth,
            turn,
        });
    }

    fn set_menu(&mut self, open: bool) {
        let (w, h) = render::gui_size();
        if open {
            self.menu.show(w, h);
        } else if self.menu.open {
            self.menu.close();
            self.apply();
        }
        input::claim_wheel(self.menu.open);
        self.update_zoom();
    }

    fn click(&mut self, secondary: bool) {
        let (w, h) = render::gui_size();
        let before = self.cfg.text();
        match self.menu.click(&mut self.cfg, w, h, secondary) {
            menu::Click::Close => self.set_menu(false),
            menu::Click::Message(text) => {
                if self.cfg.is_on(Module::Notify) {
                    self.notify(text);
                }
            }
            menu::Click::None => {}
        }
        if before != self.cfg.text() {
            self.apply();
        }
    }

    /// Сглаживает позицию между тиками.
    fn smooth(&mut self, seconds: f32) {
        let Some(p) = game::get_player() else { return };
        let now = [p.x, p.y, p.z];
        if now != self.to {
            let jump = (0..3).any(|i| (now[i] - self.to[i]).abs() > 8.0);
            self.from = if jump { now } else { self.feet };
            self.to = now;
            self.lerp = 0.0;
        }
        self.lerp = (self.lerp + seconds * 20.0).min(1.0);
        for i in 0..3 {
            self.feet[i] = self.from[i] + (self.to[i] - self.from[i]) * f64::from(self.lerp);
        }
        let k = (seconds * 14.0).min(1.0);
        let sneak = input::mapping("key.sneak").is_some_and(|m| m.down);
        let eye = if sneak { 1.27 } else { effects::EYE };
        self.eye += (eye - self.eye) * f64::from(k);
        let fov = if self.speed > 4.8 { 1.15 } else { 1.0 };
        self.fov_mod += (fov - self.fov_mod) * k;
    }

    fn key(&mut self, name: &str) {
        match name {
            "view" => self.menu.view = (self.menu.view + 1) % 3,
            "menu" => {
                let open = !self.menu.open;
                self.set_menu(open);
            }
            "zoom" if self.cfg.is_on(Module::Zoom) && !self.menu.open => self.set_zoom(true),
            "wp" if self.cfg.is_on(Module::Waypoint) => {
                let text = self.set_waypoint().unwrap_or_else(|e| e);
                self.notify(text);
            }
            _ => {
                let Some(n) = name.strip_prefix("bind").and_then(|n| n.parse::<u8>().ok()) else {
                    return;
                };
                if self.menu.open {
                    return;
                }
                let mut changed = false;
                for m in Module::ALL {
                    if self.cfg.binds[*m as usize] == n {
                        self.cfg.toggle(*m);
                        changed = true;
                        if self.cfg.is_on(Module::Notify) {
                            let state = if self.cfg.is_on(*m) { "ON" } else { "OFF" };
                            self.notify(format!("{} {state}", m.title()));
                        }
                    }
                }
                if changed {
                    self.apply();
                }
            }
        }
    }
}

impl Mod for RootVisuals {
    fn init() -> Result<(Self, Registration), String> {
        let mut m = RootVisuals {
            cfg: Config::load(),
            waypoints: waypoints::Waypoints::load(),
            eye: effects::EYE,
            fov_mod: 1.0,
            ..Default::default()
        };
        for (name, title, key) in KEYS {
            input::register_key(name, title, key)?;
        }
        m.apply();
        Ok((m, Registration::new().command("rv").on_frame().on_tick().on_chat()))
    }

    fn tick(&mut self, tick: u64) {
        if game::get_player().is_some() {
            self.night_vision();
            self.time_changer(tick);
        }
        let pos = game::get_player().map(|p| (p.x, p.z));
        if let (Some((x, z)), Some((lx, lz))) = (pos, self.last_pos) {
            let ticks = tick.saturating_sub(self.last_tick).max(1) as f64;
            self.speed = ((x - lx).hypot(z - lz) * 20.0 / ticks * 10.0).round() / 10.0;
        }
        let previous = self.last_pos;
        self.last_pos = pos;
        let ticks = tick.saturating_sub(self.last_tick).max(1) as f64;
        match (pos, previous) {
            (Some((x, z)), Some((lx, lz))) if (x - lx).hypot(z - lz) < 10.0 => {
                self.velocity[0] = (x - lx) / ticks;
                self.velocity[2] = (z - lz) / ticks;
            }
            _ => self.velocity = [0.0; 3],
        }
        if let Some(p) = game::get_player() {
            let dy = p.y - self.last_y;
            self.grounded = dy.abs() < 0.001;
            self.falling = dy < -0.05;
            self.velocity[1] = if dy.abs() < 4.0 { dy } else { 0.0 };
            self.peak = if self.grounded || dy.abs() > 8.0 { p.y } else { self.peak.max(p.y) };
            self.fall = self.peak - p.y;
            let at = [p.x, p.y, p.z];
            // При прыжках подряд игрок не стоит на земле ни одного целого тика,
            // поэтому прыжок виден как резкий взлёт после падения или стояния.
            let jump = self.jumped && dy > 0.2 && self.last_dy < 0.05;
            // Приземление после высоты от трёх блоков — салют.
            if self.cfg.is_on(Module::Confetti) && self.fall > 3.0 && dy > self.last_dy + 0.1 && dy > -0.05 {
                self.confetti = Some((at, 0.0));
            }
            let landed = self.last_dy < -0.1 && dy > self.last_dy + 0.1 && (dy > -0.05 || jump);
            if jump {
                let ground = previous.map_or(at, |(x, z)| [x, self.last_y, z]);
                if self.cfg.is_on(Module::JumpCircle) {
                    self.effects.jump(ground, false);
                }
                self.extra.jumps += 1;
            } else if landed && self.cfg.is_on(Module::LandCircle) {
                self.effects.jump(at, true);
            }
            self.jumped = input::mapping("key.jump").is_some_and(|m| m.down);
            self.last_dy = dy;
            self.last_y = p.y;
            self.extra.health(p.health, at);
            if !self.cfg.is_on(Module::Breadcrumbs) {
                self.crumbs.clear();
            } else if self.crumbs.last().is_none_or(|c| {
                (0..3).map(|i| (c[i] - at[i]).powi(2)).sum::<f64>() > 2.25
            }) {
                if self.crumbs.len() >= 200 {
                    self.crumbs.remove(0);
                }
                self.crumbs.push(at);
            }
            if let Some((lx, lz)) = previous {
                let step = (p.x - lx).hypot(p.z - lz);
                // Телепорты не считаем.
                if step < 10.0 {
                    self.trip = if self.cfg.is_on(Module::Trip) { self.trip + step } else { 0.0 };
                    self.extra.distance += step;
                }
            }
            if self.cfg.is_on(Module::Footprints) && self.grounded {
                self.effects.footprint(at, p.yaw);
            }
        }
        self.last_tick = tick;
    }

    fn frame(&mut self, seconds: f32) {
        self.session += seconds;
        self.smooth(seconds);
        self.optimize(seconds);
        self.anim.age(&self.cfg, seconds);
        if self.toast.0 != self.last_toast {
            self.last_toast = self.toast.0.clone();
            self.toast_age = 0.0;
        }
        self.toast_age = if self.toast.1 > 0.0 { self.toast_age + seconds } else { 0.0 };
        for (effect, life) in [(&mut self.confetti, 1.6), (&mut self.strike, 0.35)] {
            if let Some((_, age)) = effect {
                *age += seconds;
                if *age > life {
                    *effect = None;
                }
            }
        }
        self.popup.1 = (self.popup.1 - seconds).max(0.0);
        if self.cfg.is_on(Module::SlotPopup) {
            let now = input::held().map(|i| (i.slot, i.id));
            if now != self.slot {
                if let Some((_, id)) = &now {
                    let name = id.rsplit(':').next().unwrap_or("").replace('_', " ");
                    self.popup = (name, 1.5);
                }
                self.slot = now;
            }
        }
        self.click_flash = (self.click_flash - seconds).max(0.0);
        self.effects.age(seconds);
        self.extra.age(seconds);
        self.swing = (self.swing - seconds * 4.0).max(0.0);
        self.toast.1 = (self.toast.1 - seconds).max(0.0);
        if self.cfg.is_on(Module::Stopwatch) {
            self.stopwatch += seconds;
        } else {
            self.stopwatch = 0.0;
        }
        if self.cfg.is_on(Module::Trajectory) || self.menu.view != 0 {
            self.blocks.observe(self.eye);
        }
        self.max_speed = self.max_speed.max(self.speed);
        if self.cfg.is_on(Module::BreakReminder) {
            self.rest += seconds;
            let minutes = [15.0, 30.0, 60.0][self.cfg.opt(Module::BreakReminder, "every")];
            if self.rest >= minutes * 60.0 {
                self.rest = 0.0;
                self.toast = ("Пора сделать перерыв".into(), 8.0);
            }
        } else {
            self.rest = 0.0;
        }
        if self.cfg.is_on(Module::Afterimage) {
            self.ghost_wait += seconds;
            if self.ghost_wait >= 0.09 {
                self.ghost_wait = 0.0;
                self.ghosts.push(self.feet);
                if self.ghosts.len() > 5 {
                    self.ghosts.remove(0);
                }
            }
        } else {
            self.ghosts.clear();
        }
        self.sample += seconds;
        if self.sample >= 0.1 {
            self.sample = 0.0;
            let (cps, _) = input::clicks_per_second();
            for (history, value) in [
                (&mut self.cps_history, cps as f32),
                (&mut self.speed_history, self.speed as f32),
                (&mut self.fps_history, render::frame_stats().fps as f32),
            ] {
                history.push(value);
                if history.len() > 40 {
                    history.remove(0);
                }
            }
        }
        for event in input::poll() {
            match event {
                Event::Wheel(amount) if self.menu.open => {
                    let (w, h) = render::gui_size();
                    self.menu.wheel(amount, w, h);
                }
                Event::KeyDown(name) => self.key(&name),
                Event::KeyUp(name) if name == "zoom" && self.zooming => self.set_zoom(false),
                _ => {}
            }
        }
        let down = |name: &str| input::mapping(name).is_some_and(|m| m.down);
        let attack = down("key.attack");
        let use_ = down("key.use");
        let attacked = attack && !self.attack_was_down;
        self.menu.age(seconds);
        if self.menu.open {
            let (w, h) = render::gui_size();
            self.menu.track(&self.cfg, w, h);
            if let Some(p) = game::get_player() {
                let (w, h) = render::gui_size();
                self.menu.look(p.yaw, p.pitch, w, h);
            }
            if attacked || (use_ && !self.use_was_down) {
                self.click(!attacked);
            }
            if self.menu.open {
                let (w, h) = render::gui_size();
                if self.menu.drag(&mut self.cfg, attack, w, h) {
                    self.apply();
                }
            }
        }
        // Зажатый или быстро нажатый прыжок запоминаем до тика.
        self.jumped |= down("key.jump") && !self.menu.open;
        // След пишется каждый кадр по плавной позиции.
        if self.cfg.is_on(Module::Trail) && !self.menu.open {
            let life = [0.5, 1.0, 2.0][self.cfg.opt(Module::Trail, "length")];
            self.effects.step_to(self.feet, life);
        }
        self.attack_was_down = attack;
        if use_ && !self.use_was_down {
            if let Some(item) = input::held() {
                self.extra.used(&item.id);
            }
            if self.cfg.is_on(Module::ClickRipple) && !self.menu.open {
                self.effects.ripple();
            }
        }
        self.use_time = if use_ && !self.menu.open { self.use_time + seconds } else { 0.0 };
        self.use_was_down = use_;
        if !self.menu.open {
            self.watch_blocks(attack, use_);
        }
        if attacked && !self.menu.open {
            self.swing = 1.0;
            // Комбо считает только криты: удары в падении.
            if self.falling {
                self.extra.click();
            }
            if let Some(item) = input::held() {
                self.extra.attack(Some(&item.id));
            } else {
                self.extra.attack(None);
            }
            if self.cfg.is_on(Module::Strike)
                && let Some(hit) = game::raycast(5.0)
            {
                self.strike = Some(([hit.x, hit.y, hit.z], 0.0));
            }
            if self.cfg.is_on(Module::SwordSlash) {
                self.effects.slash();
            }
            // Крит: удар в падении.
            let crit = self.cfg.is_on(Module::Crit) && self.falling;
            if crit {
                self.effects.crit();
            }
            if self.cfg.is_on(Module::Particles) || crit {
                self.effects.hit();
            }
            if self.cfg.is_on(Module::HitBubble) {
                self.effects.bubble();
            }
            if self.cfg.is_on(Module::HitMarker) {
                self.click_flash = [0.08, 0.15, 0.35][self.cfg.opt(Module::HitMarker, "time")];
            }
            if self.cfg.is_on(Module::Shake) {
                let power = [0.08, 0.15, 0.3][self.cfg.opt(Module::Shake, "power")];
                render::shake(power, 0.15);
            }
        }

        let shapes = draw::hud(self);
        if !shapes.is_empty() || self.drawn {
            self.drawn = !shapes.is_empty();
            render::set_hud(&shapes);
        }
    }

    fn chat(&mut self, text: &str) {
        let nick = self.cfg.nick.to_lowercase();
        if self.cfg.is_on(Module::ChatAlert) && !nick.is_empty() && text.to_lowercase().contains(&nick) {
            self.notify(format!("Chat: {}", text.chars().take(60).collect::<String>()));
        }
    }

    fn command(&mut self, _name: &str, args: &str) -> Result<Option<String>, String> {
        if args.trim().is_empty() {
            self.set_menu(true);
            return Ok(None);
        }
        match args.trim() {
            "wp" => return self.set_waypoint().map(Some),
            "wp del" => {
                let p = game::get_player().ok_or("Зайди в мир")?;
                self.waypoints.remove_nearest([p.x, p.y, p.z], &p.dimension);
                return Ok(Some("Ближняя метка убрана".into()));
            }
            "wp off" => {
                self.waypoints.clear();
                return Ok(Some("Все метки убраны".into()));
            }
            _ => {}
        }
        let reply = config::command(&mut self.cfg, args)?;
        self.apply();
        Ok(Some(reply))
    }
}

horizon_mod_sdk::export_mod!(RootVisuals);
