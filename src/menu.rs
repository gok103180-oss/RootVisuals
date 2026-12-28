//! Меню колонками, рисуется на HUD. Курсор ведётся взглядом, клик — атака.
use crate::{
    config::{Anchor, CROSSES, Config, MOVABLE, Module},
    draw::Canvas,
    options::OPTIONS,
};
use horizon_mod_sdk::render::{self, Point, QuadShape, Shape};

pub const SLOTS: u32 = 3;
/// Насколько поворачивается камера, пока открыто меню (минимум игры).
pub const TURN: f32 = 0.05;
/// Пикселей курсора на градус взгляда без замедления.
const SPEED: f32 = 4.0;

const HEADER: f32 = 18.0;
const ROW: f32 = 15.0;
const GAP: f32 = 4.0;
const BAR: f32 = 18.0;

const SAVE: u32 = 200;
const LOAD: u32 = 210;
const THEME: u32 = 300;
const ALPHA: u32 = 301;
const CROSS: u32 = 302;
const SIZE: u32 = 303;
const GAPS: u32 = 304;
const ZOOM: u32 = 305;
const FOV: u32 = 306;
const VIEW: u32 = 307;
const VIEWS: [&str; 3] = ["1st person", "F5 back", "F5 front"];
const PLACE: u32 = 310;
const ENABLE: u32 = 399;
const OPTION: u32 = 400;

#[derive(Default, Clone, Copy, PartialEq)]
enum Page {
    #[default]
    Modules,
    Configs,
    Settings,
    Module(Module),
}

#[derive(Clone, Copy)]
enum Target {
    Module(Module),
    Option(u32),
    Page(Page),
    AllOff,
    /// Режим «настроить»: клик по функции открывает её настройки.
    Setup,
    Close,
}

pub enum Click {
    None,
    Close,
    Message(String),
}

struct Area {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    target: Target,
}

#[derive(Default)]
pub struct Menu {
    pub open: bool,
    page: Page,
    cursor: (f32, f32),
    last: Option<(f32, f32)>,
    setup: bool,
    /// Положение камеры (F5): игра его модам не сообщает, считаем нажатия.
    pub view: usize,
    /// Анимация появления, 0..1.
    anim: f32,
}

fn next(value: f32, steps: &[f32]) -> f32 {
    steps.iter().copied().find(|s| *s > value).unwrap_or(steps[0])
}

fn option_label(cfg: &Config, id: u32) -> String {
    match id {
        THEME => format!("Theme: {}", if cfg.white { "White" } else { "Black" }),
        ALPHA => format!("Panel alpha: {}%", cfg.alpha),
        CROSS => format!("Crosshair: {}", cfg.cross),
        SIZE => format!("Crosshair size: {}", cfg.size),
        GAPS => format!("Crosshair gap: {}", cfg.gap),
        ZOOM => format!("Zoom: x{}", cfg.zoom),
        FOV => format!("Game FOV: {}", cfg.fov),
        ENABLE => String::new(),
        _ if id >= OPTION => {
            let i = (id - OPTION) as usize;
            let o = &OPTIONS[i];
            format!("{}: {}", o.label, o.values[usize::from(cfg.opts[i])])
        }
        _ if id >= PLACE => {
            let i = (id - PLACE) as usize;
            format!("{} position: {}", MOVABLE[i], cfg.places[i].id())
        }
        _ if id > LOAD => {
            let n = id - LOAD;
            let empty = if Config::exists(&format!("slot{n}")) { "" } else { " (empty)" };
            format!("Load slot {n}{empty}")
        }
        _ => format!("Save to slot {}", id - SAVE),
    }
}

fn choose(cfg: &mut Config, id: u32) -> Option<String> {
    match id {
        THEME => cfg.white = !cfg.white,
        ALPHA => cfg.alpha = next(cfg.alpha as f32, &[0.0, 30.0, 50.0, 70.0, 85.0, 100.0]) as u32,
        CROSS => {
            let at = CROSSES.iter().position(|c| *c == cfg.cross).unwrap_or(0);
            cfg.cross = CROSSES[(at + 1) % CROSSES.len()].into();
        }
        SIZE => cfg.size = next(cfg.size, &[2.0, 3.0, 4.0, 6.0, 8.0, 10.0]),
        GAPS => cfg.gap = next(cfg.gap, &[0.0, 2.0, 3.0, 5.0, 8.0]),
        ZOOM => cfg.zoom = next(cfg.zoom, &[2.0, 3.0, 4.0, 6.0, 8.0]),
        FOV => cfg.fov = next(cfg.fov, &[50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0]),
        _ if id >= OPTION => cfg.cycle((id - OPTION) as usize),
        _ if id >= PLACE => {
            let place = cfg.places.get_mut((id - PLACE) as usize)?;
            *place = Anchor::ALL[(*place as usize + 1) % Anchor::ALL.len()];
        }
        _ if id > LOAD => {
            return cfg
                .load_profile(&format!("slot{}", id - LOAD))
                .map_or_else(Some, Some);
        }
        _ => return cfg.save_profile(&format!("slot{}", id - SAVE)).ok(),
    }
    None
}

/// Что настраивается у функции.
fn settings_of(m: Module) -> Vec<u32> {
    let mut ids: Vec<u32> = match m {
        Module::Crosshair => vec![CROSS, SIZE, GAPS],
        Module::Zoom => vec![ZOOM],
        Module::Watermark => vec![PLACE],
        Module::Status => vec![PLACE + 1],
        Module::Item => vec![PLACE + 2],
        Module::Block => vec![PLACE + 3],
        Module::Keystrokes => vec![PLACE + 4],
        _ => Vec::new(),
    };
    ids.extend((0..OPTIONS.len()).filter(|i| OPTIONS[*i].module == m).map(|i| OPTION + i as u32));
    ids
}

/// Прямоугольник со скруглёнными углами.
fn rounded(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, color: u32) {
    let r = 3.0;
    c.fill(x, y + r, w, h - r * 2.0, color);
    let p = |x, y| Point { x, y };
    for (top, bottom, a, b) in [
        (y, y + r, r, 0.0),
        (y + h - r, y + h, 0.0, r),
    ] {
        c.out.push(Shape::Quad(QuadShape {
            corners: (p(x + a, top), p(x + w - a, top), p(x + w - b, bottom), p(x + b, bottom)),
            color,
        }));
    }
}

impl Menu {
    pub fn show(&mut self, w: f32, h: f32) {
        self.open = true;
        self.page = Page::Modules;
        self.setup = false;
        self.cursor = (w / 2.0, h / 2.0);
        self.last = None;
        self.anim = 0.0;
    }

    pub fn age(&mut self, seconds: f32) {
        self.anim = (self.anim + seconds * 6.0).min(1.0);
    }

    pub fn look(&mut self, yaw: f32, pitch: f32, w: f32, h: f32) {
        if let Some((ly, lp)) = self.last {
            let dy = (yaw - ly + 540.0).rem_euclid(360.0) - 180.0;
            let k = SPEED / TURN;
            self.cursor.0 = (self.cursor.0 + dy * k).clamp(0.0, w - 2.0);
            self.cursor.1 = (self.cursor.1 + (pitch - lp) * k).clamp(0.0, h - 2.0);
        }
        self.last = Some((yaw, pitch));
    }

    /// Ширина колонки, левый край и верх окна.
    fn frame(&self, w: f32, h: f32) -> (f32, f32, f32, f32, f32) {
        let columns = Module::GROUPS.len() as f32;
        let column = ((w - 8.0 - GAP * (columns - 1.0)) / columns).floor().min(108.0);
        let width = column * columns + GAP * (columns - 1.0);
        let rows = Module::GROUPS.iter().map(|g| g.1.len()).max().unwrap_or(0) as f32;
        let height = HEADER + rows * ROW + 4.0 + GAP + BAR;
        let x = ((w - width) / 2.0).floor();
        let y = ((h - height) / 2.0).floor().max(2.0);
        (column, x, y, width, height)
    }

    /// Всё нажимаемое на текущей странице.
    fn areas(&self, w: f32, h: f32) -> Vec<Area> {
        let (column, x, y, width, height) = self.frame(w, h);
        let mut out = Vec::new();
        let mut add = |x, y, w, h, target| out.push(Area { x, y, w, h, target });
        match self.page {
            Page::Modules => {
                for (i, (_, mods)) in Module::GROUPS.iter().enumerate() {
                    let cx = x + i as f32 * (column + GAP);
                    for (row, m) in mods.iter().enumerate() {
                        let ry = y + HEADER + row as f32 * ROW;
                        add(cx, ry, column, ROW, Target::Module(*m));
                    }
                }
            }
            Page::Configs | Page::Settings | Page::Module(_) => {
                let ids: Vec<u32> = if self.page == Page::Configs {
                    (1..=SLOTS).flat_map(|n| [SAVE + n, LOAD + n]).collect()
                } else if let Page::Module(m) = self.page {
                    std::iter::once(ENABLE).chain(settings_of(m)).collect()
                } else {
                    vec![THEME, ALPHA, FOV, VIEW]
                };
                let half = (width / 2.0).floor();
                for (n, id) in ids.into_iter().enumerate() {
                    let ox = x + (n % 2) as f32 * half;
                    let oy = y + HEADER + (n / 2) as f32 * (ROW + 4.0) + 4.0;
                    add(ox + 4.0, oy, half - 8.0, ROW, Target::Option(id));
                }
            }
        }
        let by = y + height - BAR;
        let buttons = [
            Target::Page(Page::Modules),
            Target::Page(Page::Configs),
            Target::Page(Page::Settings),
            Target::Setup,
            Target::AllOff,
            Target::Close,
        ];
        let step = (width / buttons.len() as f32).floor();
        for (i, target) in buttons.into_iter().enumerate() {
            add(x + i as f32 * step, by, step - GAP, BAR, target);
        }
        out
    }

    fn hovered<'a>(&self, areas: &'a [Area]) -> Option<&'a Area> {
        let (cx, cy) = self.cursor;
        areas
            .iter()
            .find(|a| cx >= a.x && cx < a.x + a.w && cy >= a.y && cy < a.y + a.h)
    }

    /// `secondary` — кнопка использования (ПКМ): открывает настройки функции.
    pub fn click(&mut self, cfg: &mut Config, w: f32, h: f32, secondary: bool) -> Click {
        let areas = self.areas(w, h);
        match self.hovered(&areas).map(|a| a.target) {
            Some(Target::Module(m)) if (secondary || self.setup) && !settings_of(m).is_empty() => {
                self.page = Page::Module(m);
                self.setup = false;
                Click::None
            }
            Some(Target::Module(m)) => {
                cfg.toggle(m);
                let state = if cfg.is_on(m) { "ON" } else { "OFF" };
                Click::Message(format!("{} {state}", m.title()))
            }
            Some(Target::Option(ENABLE)) => {
                if let Page::Module(m) = self.page {
                    cfg.toggle(m);
                }
                Click::None
            }
            Some(Target::Setup) => {
                self.setup = !self.setup;
                self.page = Page::Modules;
                Click::None
            }
            Some(Target::Option(VIEW)) => {
                self.view = (self.view + 1) % VIEWS.len();
                Click::None
            }
            Some(Target::Option(id)) => choose(cfg, id).map_or(Click::None, Click::Message),
            Some(Target::Page(page)) => {
                self.page = page;
                Click::None
            }
            Some(Target::AllOff) => {
                cfg.disable_all();
                Click::None
            }
            Some(Target::Close) => Click::Close,
            None => Click::None,
        }
    }

    pub fn draw(&self, c: &mut Canvas, cfg: &Config, w: f32, h: f32) {
        let (column, x, y, width, height) = self.frame(w, h);
        let ease = 1.0 - (1.0 - self.anim).powi(3);
        // Окно выезжает снизу; нажимаемые области те же, только сдвинуты.
        let slide = ((1.0 - ease) * 24.0).floor();
        let areas = self.areas(w, h);
        let hover = self.hovered(&areas);
        let ink = c.ink;
        let solid = 0xFF00_0000 | ink;
        let base = if cfg.white { 0x00FF_FFFF } else { 0x000A_0A0A };
        let panel = base | ((ease * 235.0) as u32) << 24;
        let soft = ink | 0x2400_0000;

        c.fill(0.0, 0.0, w, h, ((ease * 110.0) as u32) << 24);
        match self.page {
            Page::Modules => {
                for (i, (name, mods)) in Module::GROUPS.iter().enumerate() {
                    let cx = x + i as f32 * (column + GAP);
                    let tall = HEADER + mods.len() as f32 * ROW + 4.0;
                    rounded(c, cx, y + slide, column, tall, panel);
                    let tw = render::text_width(name);
                    c.text(cx + ((column - tw) / 2.0).floor(), y + slide + 5.0, name, ink);
                    c.fill(cx + 8.0, y + slide + HEADER - 2.0, column - 16.0, 1.0, solid);
                }
            }
            Page::Configs | Page::Settings | Page::Module(_) => {
                rounded(c, x, y + slide, width, height - BAR - GAP, panel);
                let title = match self.page {
                    Page::Configs => "CONFIGS",
                    Page::Module(m) => m.title(),
                    _ => "SETTINGS",
                };
                c.text(x + (width - render::text_width(title)) / 2.0, y + slide + 5.0, title, ink);
            }
        }

        for a in &areas {
            let over = hover.is_some_and(|o| o.x == a.x && o.y == a.y);
            let ay = a.y + slide;
            match a.target {
                Target::Module(m) => {
                    let on = cfg.is_on(m);
                    if on {
                        c.fill(a.x + 2.0, ay, a.w - 4.0, a.h - 1.0, soft);
                        c.fill(a.x + 2.0, ay, 2.0, a.h - 1.0, solid);
                    }
                    if over {
                        c.fill(a.x + 2.0, ay, a.w - 4.0, a.h - 1.0, soft);
                    }
                    c.text(a.x + 7.0, ay + 3.0, m.title(), ink);
                    // Точка: у функции есть настройки.
                    if !settings_of(m).is_empty() {
                        let size = if self.setup { 4.0 } else { 2.0 };
                        c.fill(a.x + 3.0, ay + 6.0, size, size, solid);
                    }
                    // Переключатель, если название оставляет место.
                    if render::text_width(m.title()) + 28.0 < a.w {
                        let (sx, sy) = (a.x + a.w - 18.0, ay + 4.0);
                        rounded(c, sx, sy, 14.0, 7.0, if on { solid } else { 0x8070_7070 });
                        let knob = if on { sx + 8.0 } else { sx + 1.0 };
                        c.fill(knob, sy + 1.0, 5.0, 5.0, if on { 0xFF00_0000 | base } else { solid });
                    }
                }
                Target::Option(id) => {
                    rounded(c, a.x, ay, a.w, a.h, if over { ink | 0x5000_0000 } else { soft });
                    let label = if id == ENABLE {
                        let on = matches!(self.page, Page::Module(m) if cfg.is_on(m));
                        format!("Enabled: {}", if on { "ON" } else { "OFF" })
                    } else if id == VIEW {
                        format!("Camera: {}", VIEWS[self.view])
                    } else {
                        option_label(cfg, id)
                    };
                    c.text(a.x + 6.0, ay + 4.0, &label, ink);
                }
                _ => {
                    let (label, active) = match a.target {
                        Target::Page(p) => {
                            let name = match p {
                                Page::Modules => "Modules",
                                Page::Configs => "Configs",
                                _ => "Settings",
                            };
                            (name, p == self.page)
                        }
                        Target::Setup => ("Setup", self.setup),
                        Target::AllOff => ("Disable all", false),
                        _ => ("Close", false),
                    };
                    rounded(c, a.x, ay, a.w, a.h, panel);
                    if over || active {
                        rounded(c, a.x, ay, a.w, a.h, ink | 0x4000_0000);
                    }
                    let tw = render::text_width(label);
                    c.text(a.x + ((a.w - tw) / 2.0).floor(), ay + 5.0, label, ink);
                }
            }
        }

        // Подсказка к функции под курсором.
        if let Some(Target::Module(m)) = hover.map(|a| a.target) {
            let about = m.about();
            let tw = render::text_width(about) + 10.0;
            let tx = (self.cursor.0 + 10.0).min(w - tw - 2.0);
            let ty = (self.cursor.1 + 12.0).min(h - 16.0);
            rounded(c, tx, ty, tw, 14.0, 0xFF00_0000 | base);
            c.text(tx + 5.0, ty + 3.0, about, ink);
        }

        let (cx, cy) = self.cursor;
        for (color, o) in [(0xFF00_0000, 1.0), (0xFFFF_FFFF, 0.0)] {
            let p = |x: f32, y: f32| Point { x: cx + x, y: cy + y };
            c.out.push(Shape::Quad(QuadShape {
                corners: (p(-o, -o * 2.0), p(8.0 + o * 2.0, 6.0 + o), p(3.0, 6.0 + o), p(-o, 10.0 + o * 2.0)),
                color,
            }));
        }
    }
}
