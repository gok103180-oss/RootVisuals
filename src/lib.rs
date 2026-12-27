//! RootVisuals: чёрно-белые визуалы для Horizon Android 0.7.8.
mod config;
mod draw;
mod effects;
mod extra;
mod menu;

use config::{Config, Module};
use horizon_mod_sdk::{
    Mod, Registration, command, game,
    input::{self, Event},
    render::{self, Corner, FarTerrain, Minimap, Zoom},
    ui::{self, Screen},
};

const KEYS: [(&str, &str, &str); 3] = [
    ("menu", "RootVisuals: menu", "key.keyboard.right.shift"),
    ("zoom", "RootVisuals: zoom", "key.keyboard.c"),
    ("wp", "RootVisuals: waypoint", "key.keyboard.b"),
];

#[derive(Default)]
pub struct RootVisuals {
    pub cfg: Config,
    pub menu: menu::Menu,
    screen_open: bool,
    /// Уведомление и сколько секунд ему осталось.
    pub toast: (String, f32),
    night_applied: bool,
    pub zooming: bool,
    attack_was_down: bool,
    jump_was_down: bool,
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
    fn open_screen(&mut self) {
        self.screen_open = true;
        ui::open_screen(&Screen {
            title: self.menu.title(),
            widgets: self.menu.widgets(&self.cfg),
        });
    }

    pub fn notify(&mut self, text: String) {
        self.toast = (text, 2.5);
    }

    /// Всё, что надо поменять после изменения настроек.
    pub fn apply(&mut self) {
        self.cfg.save();
        render::set_minimap(self.cfg.is_on(Module::Minimap).then(|| Minimap {
            corner: Corner::TopRight,
            size: 80.0,
            blocks_per_pixel: 1.0,
            rotate: true,
            round: false,
        }));
        render::set_far_terrain(self.cfg.is_on(Module::FarTerrain).then(|| FarTerrain {
            distance: 128,
            reduced: true,
        }));
        if !self.cfg.is_on(Module::Zoom) {
            self.set_zoom(false);
        }
        ui::set_settings(&self.menu.widgets(&self.cfg));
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

    fn set_zoom(&mut self, on: bool) {
        self.zooming = on;
        let factor = if on { self.cfg.zoom } else { 1.0 };
        render::set_zoom(Zoom {
            factor,
            smooth: true,
            turn: 1.0 / factor,
        });
    }

    fn key(&mut self, name: &str) {
        match name {
            "menu" => {
                self.menu.home();
                self.open_screen();
            }
            "zoom" if self.cfg.is_on(Module::Zoom) => self.set_zoom(true),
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
        }
        let pos = game::get_player().map(|p| (p.x, p.z));
        if let (Some((x, z)), Some((lx, lz))) = (pos, self.last_pos) {
            let ticks = tick.saturating_sub(self.last_tick).max(1) as f64;
            self.speed = ((x - lx).hypot(z - lz) * 20.0 / ticks * 10.0).round() / 10.0;
        }
        let previous = self.last_pos;
        self.last_pos = pos;
        if let Some(p) = game::get_player() {
            self.grounded = (p.y - self.last_y).abs() < 0.001;
            self.falling = p.y < self.last_y - 0.05;
            self.last_y = p.y;
            self.extra.health(p.health, [p.x, p.y, p.z]);
            if let Some((lx, lz)) = self.last_pos.zip(previous).map(|(_, old)| old) {
                let step = (p.x - lx).hypot(p.z - lz);
                // Телепорты не считаем.
                if step < 10.0 {
                    self.extra.distance += step;
                }
            }
            if self.cfg.is_on(Module::Trail) {
                self.effects.step_to([p.x, p.y, p.z]);
            }
        }
        self.last_tick = tick;
    }

    fn frame(&mut self, seconds: f32) {
        self.session += seconds;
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
        let jump = down("key.jump");
        if jump && !self.jump_was_down && self.grounded {
            if let Some(p) = game::get_player() {
                self.effects.jump([p.x, p.y, p.z]);
                self.extra.jumps += 1;
            }
        }
        self.jump_was_down = jump;
        self.attack_was_down = attack;
        if use_ && !self.use_was_down {
            if let Some(item) = input::held() {
                self.extra.used(&item.id);
            }
        }
        self.use_was_down = use_;
        if attacked {
            self.swing = 1.0;
            self.extra.click();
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
                self.click_flash = 0.15;
            }
            if self.cfg.is_on(Module::Shake) {
                render::shake(0.15, 0.15);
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
            self.menu.home();
            self.open_screen();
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

    fn ui_select(&mut self, id: u32, _row: u32) {
        let message = self.menu.select(id, &mut self.cfg);
        if let Some(text) = message
            && self.cfg.is_on(Module::Notify)
        {
            self.notify(text);
        }
        self.apply();
        if self.screen_open {
            self.open_screen();
        }
    }

    fn ui_closed(&mut self) {
        self.screen_open = false;
    }

    fn ui_settings_opened(&mut self) {
        self.screen_open = false;
        self.menu.home();
        ui::set_settings(&self.menu.widgets(&self.cfg));
    }
}

horizon_mod_sdk::export_mod!(RootVisuals);
