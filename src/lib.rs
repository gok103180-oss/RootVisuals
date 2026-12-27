//! RootVisuals: чёрно-белые визуалы для Horizon Android 0.7.8.
mod config;
mod draw;
mod menu;

use config::{Config, Module};
use horizon_mod_sdk::{
    Mod, Registration, game,
    input::{self, Event},
    render::{self, Corner, Minimap, Zoom},
    ui::{self, ButtonWidget, Screen, Widget},
};

const THEME: u32 = 100;
const KEYS: [(&str, &str, &str); 7] = [
    ("menu", "RootVisuals: menu", "key.keyboard.right.shift"),
    ("up", "RootVisuals: up", "key.keyboard.up"),
    ("down", "RootVisuals: down", "key.keyboard.down"),
    ("left", "RootVisuals: previous tab", "key.keyboard.left"),
    ("right", "RootVisuals: next tab", "key.keyboard.right"),
    ("ok", "RootVisuals: toggle", "key.keyboard.enter"),
    ("zoom", "RootVisuals: zoom", "key.keyboard.c"),
];

#[derive(Default)]
pub struct RootVisuals {
    pub cfg: Config,
    pub menu: menu::Menu,
    screen_open: bool,
    zooming: bool,
    attack_was_down: bool,
    /// Секунды, пока виден эффект клика.
    pub click_flash: f32,
    pub session: f32,
    /// Скорость, блоков в секунду.
    pub speed: f64,
    last_pos: Option<(f64, f64)>,
    last_tick: u64,
    shown: String,
}

impl RootVisuals {
    fn widgets(&self) -> Vec<Widget> {
        let mut list: Vec<Widget> = Module::ALL
            .iter()
            .enumerate()
            .map(|(i, m)| {
                Widget::Button(ButtonWidget {
                    id: i as u32,
                    label: format!("{}: {}", m.title(), if self.cfg.is_on(*m) { "ON" } else { "OFF" }),
                })
            })
            .collect();
        list.push(Widget::Button(ButtonWidget {
            id: THEME,
            label: format!("Theme: {}", if self.cfg.white { "White" } else { "Black" }),
        }));
        list
    }

    fn open_screen(&mut self) {
        self.screen_open = true;
        ui::open_screen(&Screen {
            title: "RootVisuals".into(),
            widgets: self.widgets(),
        });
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
        if !self.cfg.is_on(Module::Zoom) {
            self.set_zoom(false);
        }
        ui::set_settings(&self.widgets());
        self.shown.clear();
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

    fn set_menu(&mut self, open: bool) {
        self.menu.open = open;
        input::claim_wheel(open);
        self.shown.clear();
    }

    fn key(&mut self, name: &str) {
        match name {
            "menu" => {
                let open = !self.menu.open;
                self.set_menu(open);
            }
            "zoom" if self.cfg.is_on(Module::Zoom) => self.set_zoom(true),
            "up" if self.menu.open => self.menu.step(-1),
            "down" if self.menu.open => self.menu.step(1),
            "left" if self.menu.open => self.menu.tab(-1),
            "right" if self.menu.open => self.menu.tab(1),
            "ok" if self.menu.open => {
                self.cfg.toggle(self.menu.selected());
                self.apply();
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
        Ok((m, Registration::new().command("rv").on_frame().on_tick()))
    }

    fn tick(&mut self, tick: u64) {
        let pos = game::get_player().map(|p| (p.x, p.z));
        if let (Some((x, z)), Some((lx, lz))) = (pos, self.last_pos) {
            let ticks = tick.saturating_sub(self.last_tick).max(1) as f64;
            self.speed = ((x - lx).hypot(z - lz) * 20.0 / ticks * 10.0).round() / 10.0;
        }
        self.last_pos = pos;
        self.last_tick = tick;
    }

    fn frame(&mut self, seconds: f32) {
        self.session += seconds;
        self.click_flash = (self.click_flash - seconds).max(0.0);
        for event in input::poll() {
            match event {
                Event::KeyDown(name) => self.key(&name),
                Event::KeyUp(name) if name == "zoom" && self.zooming => self.set_zoom(false),
                Event::Wheel(w) if self.menu.open => self.menu.step(if w > 0.0 { -1 } else { 1 }),
                _ => {}
            }
        }
        let attack = input::mapping("key.attack").is_some_and(|m| m.down);
        if attack && !self.attack_was_down {
            if self.cfg.is_on(Module::HitMarker) {
                self.click_flash = 0.15;
            }
            if self.cfg.is_on(Module::Shake) {
                render::shake(0.15, 0.15);
            }
        }
        self.attack_was_down = attack;

        let shapes = draw::hud(self);
        let state = format!("{shapes:?}");
        if state != self.shown {
            render::set_hud(&shapes);
            self.shown = state;
        }
    }

    fn command(&mut self, _name: &str, args: &str) -> Result<Option<String>, String> {
        if args.trim().is_empty() {
            self.open_screen();
            return Ok(None);
        }
        let reply = config::command(&mut self.cfg, args)?;
        self.apply();
        Ok(Some(reply))
    }

    fn ui_select(&mut self, id: u32, _row: u32) {
        if id == THEME {
            self.cfg.white = !self.cfg.white;
        } else if let Some(module) = Module::ALL.get(id as usize) {
            self.cfg.toggle(*module);
        } else {
            return;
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
        ui::set_settings(&self.widgets());
    }
}

horizon_mod_sdk::export_mod!(RootVisuals);
