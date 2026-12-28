//! RootVisuals: чёрно-белые визуалы для Horizon Android 0.7.8.
mod config;
mod draw;
mod effects;
mod extra;
mod menu;
mod options;

use config::{Config, Module};
use horizon_mod_sdk::{
    Mod, Registration, command, game,
    input::{self, Event},
    render::{self, Corner, FarTerrain, Minimap, Zoom},
};

const KEYS: [(&str, &str, &str); 4] = [
    ("view", "RootVisuals: follow F5", "key.keyboard.f5"),
    ("menu", "RootVisuals: menu", "key.keyboard.right.shift"),
    ("zoom", "RootVisuals: zoom", "key.keyboard.c"),
    ("wp", "RootVisuals: waypoint", "key.keyboard.b"),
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
}

impl RootVisuals {
    pub fn notify(&mut self, text: String) {
        self.toast = (text, 2.5);
    }

    /// Всё, что надо поменять после изменения настроек.
    pub fn apply(&mut self) {
        self.cfg.save();
        render::set_minimap(self.cfg.is_on(Module::Minimap).then(|| Minimap {
            corner: Corner::TopRight,
            size: [64.0, 80.0, 112.0][self.cfg.opt(Module::Minimap, "size")],
            blocks_per_pixel: 1.0,
            rotate: true,
            round: self.cfg.opt(Module::Minimap, "shape") == 1,
        }));
        render::set_far_terrain(self.cfg.is_on(Module::FarTerrain).then(|| FarTerrain {
            distance: [64, 128, 256][self.cfg.opt(Module::FarTerrain, "distance")],
            reduced: true,
        }));
        if !self.cfg.is_on(Module::Zoom) {
            self.zooming = false;
        }
        self.update_zoom();
    }

    fn set_waypoint(&mut self) -> Result<String, String> {
        let p = game::get_player().ok_or("Зайди в мир")?;
        self.extra.waypoint = Some([p.x, p.y, p.z]);
        Ok("Метка поставлена".into())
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
            (self.cfg.zoom, true, 1.0 / self.cfg.zoom)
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
        } else {
            self.menu.open = false;
        }
        self.update_zoom();
    }

    fn click(&mut self, secondary: bool) {
        let (w, h) = render::gui_size();
        let before = self.cfg.clone_state();
        match self.menu.click(&mut self.cfg, w, h, secondary) {
            menu::Click::Close => self.set_menu(false),
            menu::Click::Message(text) => {
                if self.cfg.is_on(Module::Notify) {
                    self.notify(text);
                }
            }
            menu::Click::None => {}
        }
        if before != self.cfg.clone_state() {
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
            _ => {}
        }
    }
}

impl Mod for RootVisuals {
    fn init() -> Result<(Self, Registration), String> {
        let mut m = RootVisuals {
            cfg: Config::load(),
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
        if let Some(p) = game::get_player() {
            let dy = p.y - self.last_y;
            self.grounded = dy.abs() < 0.001;
            self.falling = dy < -0.05;
            let at = [p.x, p.y, p.z];
            // При прыжках подряд игрок не стоит на земле ни одного целого тика,
            // поэтому прыжок виден как резкий взлёт после падения или стояния.
            let jump = self.jumped && dy > 0.2 && self.last_dy < 0.05;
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
            if let Some((lx, lz)) = previous {
                let step = (p.x - lx).hypot(p.z - lz);
                // Телепорты не считаем.
                if step < 10.0 {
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
        self.click_flash = (self.click_flash - seconds).max(0.0);
        self.effects.age(seconds);
        self.extra.age(seconds);
        self.swing = (self.swing - seconds * 4.0).max(0.0);
        self.toast.1 = (self.toast.1 - seconds).max(0.0);
        for event in input::poll() {
            match event {
                Event::KeyDown(name) => self.key(&name),
                Event::KeyUp(name) if name == "zoom" && self.zooming => self.set_zoom(false),
                _ => {}
            }
        }
        let down = |name: &str| input::mapping(name).is_some_and(|m| m.down);
        let attack = down("key.attack");
        let use_ = down("key.use");
        let attacked = attack && !self.attack_was_down;
        if self.menu.open {
            if let Some(p) = game::get_player() {
                let (w, h) = render::gui_size();
                self.menu.look(p.yaw, p.pitch, w, h);
            }
            self.menu.age(seconds);
            if attacked || (use_ && !self.use_was_down) {
                self.click(!attacked);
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
        }
        self.use_was_down = use_;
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
            "wp off" => {
                self.extra.waypoint = None;
                return Ok(Some("Метка убрана".into()));
            }
            _ => {}
        }
        let reply = config::command(&mut self.cfg, args)?;
        self.apply();
        Ok(Some(reply))
    }
}

horizon_mod_sdk::export_mod!(RootVisuals);
