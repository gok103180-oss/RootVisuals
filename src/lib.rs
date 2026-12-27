//! RootVisuals: чёрно-белые визуалы для Horizon Android 0.7.8.
use horizon_mod_sdk::{
    Mod, Registration, game,
    input::{self, Event},
    render::{self, FillShape, Point, Rect, Shape, TextShape},
    storage,
    ui::{self, ButtonWidget, Screen, Widget},
};

const NAMES: [&str; 4] = ["Watermark", "FPS", "Coords", "Crosshair"];
const KEYS: [&str; 4] = ["watermark", "fps", "coords", "crosshair"];
const INVERT: u32 = 100;

#[derive(Default)]
struct RootVisuals {
    on: [bool; 4],
    /// false: чёрные плашки, true: белые.
    invert: bool,
    menu_open: bool,
    shown: String,
}

fn label(name: &str, on: bool) -> String {
    format!("{name}: {}", if on { "ON" } else { "OFF" })
}

fn saved(key: &str, default: bool) -> bool {
    storage::get(key).map_or(default, |v| v == b"1")
}

fn save(key: &str, value: bool) {
    let _ = storage::set(key, if value { b"1" } else { b"0" });
}

fn fill(out: &mut Vec<Shape>, x: f32, y: f32, w: f32, h: f32, color: u32) {
    out.push(Shape::Fill(FillShape {
        rect: Rect { x, y, w, h },
        color,
    }));
}

impl RootVisuals {
    fn widgets(&self) -> Vec<Widget> {
        let mut list: Vec<Widget> = (0..NAMES.len())
            .map(|i| {
                Widget::Button(ButtonWidget {
                    id: i as u32,
                    label: label(NAMES[i], self.on[i]),
                })
            })
            .collect();
        list.push(Widget::Button(ButtonWidget {
            id: INVERT,
            label: format!("Theme: {}", if self.invert { "White" } else { "Black" }),
        }));
        list
    }

    fn open_menu(&mut self) {
        self.menu_open = true;
        ui::open_screen(&Screen {
            title: "RootVisuals".into(),
            widgets: self.widgets(),
        });
    }

    /// Плашка с текстом и белой (или чёрной) полоской слева.
    fn panel(&self, out: &mut Vec<Shape>, y: f32, text: String) {
        let (back, ink) = if self.invert {
            (0xD0FF_FFFF, 0x00_0000)
        } else {
            (0xB000_0000, 0xFF_FFFF)
        };
        let width = render::text_width(&text) + 10.0;
        fill(out, 4.0, y, width, 14.0, back);
        fill(out, 4.0, y, 2.0, 14.0, 0xFF00_0000 | ink);
        out.push(Shape::Text(TextShape {
            text,
            at: Point { x: 10.0, y: y + 3.0 },
            color: ink,
            centered: false,
            shadow: !self.invert,
        }));
    }

    fn draw(&mut self) {
        let fps = render::frame_stats().fps;
        let pos = game::get_player().map(|p| {
            format!("XYZ {} {} {}", p.x.floor(), p.y.floor(), p.z.floor())
        });
        let (w, h) = render::gui_size();
        // Перерисовываем, только если что-то изменилось.
        let state = format!("{:?}{}{fps}{pos:?}{w}{h}", self.on, self.invert);
        if state == self.shown {
            return;
        }
        self.shown = state;

        let mut out = Vec::new();
        let mut y = 4.0;
        let lines = [
            self.on[0].then(|| "RootVisuals".to_string()),
            self.on[1].then(|| format!("{fps} FPS")),
            pos.filter(|_| self.on[2]),
        ];
        for text in lines.into_iter().flatten() {
            self.panel(&mut out, y, text);
            y += 16.0;
        }
        if self.on[3] {
            let (x, y) = ((w / 2.0).floor(), (h / 2.0).floor());
            for (dx, dy, rw, rh) in [
                (-6.0, 0.0, 4.0, 1.0),
                (3.0, 0.0, 4.0, 1.0),
                (0.0, -6.0, 1.0, 4.0),
                (0.0, 3.0, 1.0, 4.0),
            ] {
                fill(&mut out, x + dx - 1.0, y + dy - 1.0, rw + 2.0, rh + 2.0, 0xFF00_0000);
                fill(&mut out, x + dx, y + dy, rw, rh, 0xFFFF_FFFF);
            }
        }
        render::set_hud(&out);
    }
}

impl Mod for RootVisuals {
    fn init() -> Result<(Self, Registration), String> {
        let mut m = RootVisuals::default();
        for i in 0..KEYS.len() {
            m.on[i] = saved(KEYS[i], true);
        }
        m.invert = saved("invert", false);
        input::register_key("menu", "Open RootVisuals menu", "key.keyboard.right.shift")?;
        ui::set_settings(&m.widgets());
        Ok((m, Registration::new().command("rv").on_frame()))
    }

    fn frame(&mut self, _seconds: f32) {
        for event in input::poll() {
            if matches!(&event, Event::KeyDown(name) if name == "menu") {
                self.open_menu();
            }
        }
        self.draw();
    }

    fn command(&mut self, _name: &str, _args: &str) -> Result<Option<String>, String> {
        self.open_menu();
        Ok(None)
    }

    fn ui_select(&mut self, id: u32, _row: u32) {
        if id == INVERT {
            self.invert = !self.invert;
            save("invert", self.invert);
        } else if let Some(on) = self.on.get_mut(id as usize) {
            *on = !*on;
            let value = *on;
            save(KEYS[id as usize], value);
        } else {
            return;
        }
        ui::set_settings(&self.widgets());
        if self.menu_open {
            self.open_menu();
        }
        self.draw();
    }

    fn ui_closed(&mut self) {
        self.menu_open = false;
    }

    fn ui_settings_opened(&mut self) {
        self.menu_open = false;
        ui::set_settings(&self.widgets());
    }
}

horizon_mod_sdk::export_mod!(RootVisuals);
