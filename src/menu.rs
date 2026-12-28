//! ClickGUI в стиле визуал-клиентов: окна категорий, настройки под функцией,
//! ползунки, перетаскивание. Курсор ведётся взглядом, атака — ЛКМ,
//! использование — ПКМ.
use crate::{
    anim,
    config::{BINDS, Config, ELEMENTS, MAX_PROFILES, Module, PRESETS},
    draw::Canvas,
    effects,
    options::{self, OPTIONS, THEMES},
};
use horizon_mod_sdk::{
    render::{self, Point, QuadShape, Shape},
    storage,
};

/// Насколько поворачивается камера, пока открыто меню (минимум игры).
pub const TURN: f32 = 0.05;
/// Пикселей курсора на градус взгляда без замедления.
const SPEED: f32 = 4.0;
const HEADER: f32 = 16.0;
const ROW: f32 = 13.0;
const GAP: f32 = 4.0;
const BAR: f32 = 16.0;
const PANELS: usize = Module::GROUPS.len();
const LAYOUT: &str = "gui";

/// Размеры блоков в редакторе HUD и место по умолчанию (доли экрана).
const BOXES: [(&str, f32, f32, f32, f32); ELEMENTS.len()] = [
    ("Info", 90.0, 39.0, 0.0, 0.0),
    ("Status", 110.0, 32.0, 0.0, 1.0),
    ("Item", 90.0, 20.0, 1.0, 1.0),
    ("Block", 90.0, 16.0, 0.5, 0.62),
    ("Keystrokes", 64.0, 58.0, 0.0, 0.7),
    ("Module List", 80.0, 70.0, 1.0, 0.0),
    ("Speed Graph", 90.0, 34.0, 1.0, 0.45),
    ("FPS Graph", 90.0, 34.0, 1.0, 0.65),
    ("WP List", 90.0, 50.0, 0.0, 0.45),
];

#[derive(Default, Clone, Copy, PartialEq)]
enum Page {
    #[default]
    Gui,
    Themes,
    Configs,
    Hud,
}

const PAGES: [(Page, &str); 4] = [
    (Page::Gui, "Modules"),
    (Page::Themes, "Themes"),
    (Page::Configs, "Configs"),
    (Page::Hud, "HUD Editor"),
];

#[derive(Clone, Copy, PartialEq)]
enum Target {
    Header(usize),
    Module(Module),
    /// Переключатель или выбор из списка.
    Cycle(usize),
    Slider(usize),
    /// Цвет: номер настройки.
    Swatches(usize),
    Bind(Module),
    Scroll(usize, i32),
    Page(Page),
    Theme(usize),
    Load(usize),
    Save(usize),
    Delete(usize),
    New,
    Preset(usize),
    Element(usize),
    ResetHud,
    ResetPanels,
    AllOff,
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
    /// Насколько строка проявилась при раскрытии.
    alpha: f32,
}

#[derive(Default, Clone, Copy)]
struct Panel {
    /// Доля свёрнутости, 0 — развёрнуто.
    rolled: f32,
    /// Где нарисовано окно: догоняет `at` при перетаскивании.
    soft: Option<(f32, f32)>,
    /// Остаток плавной прокрутки, в строках.
    lag: f32,
    /// None — на месте по умолчанию.
    at: Option<(f32, f32)>,
    closed: bool,
    scroll: usize,
}

#[derive(Default)]
pub struct Menu {
    pub open: bool,
    page: Page,
    cursor: (f32, f32),
    last: Option<(f32, f32)>,
    /// Функции с раскрытыми настройками.
    expanded: Vec<Module>,
    panels: [Panel; PANELS],
    /// Что тащим, пока зажата атака, и смещение от курсора.
    drag: Option<(Target, f32, f32)>,
    profiles: Vec<String>,
    /// Конфиг, ждущий повторного нажатия «удалить».
    confirm: Option<usize>,
    /// Положение камеры (F5): игра его модам не сообщает, считаем нажатия.
    pub view: usize,
    /// Анимация появления, 0..1.
    anim: f32,
    /// Раскрытие настроек по функциям, 0..1.
    open_part: Vec<(Module, f32)>,
    /// Нарисованный курсор догоняет настоящий.
    soft: (f32, f32),
    /// Въезд страницы, 0..1, и с какой стороны.
    turn: f32,
    side: f32,
    /// Ползунок подсветки вкладок (номер вкладки, дробный).
    tab: f32,
    /// Что под курсором и как долго.
    hover: Option<Target>,
    hover_time: f32,
    /// Волна от нажатия: точка и возраст.
    ripple: Option<((f32, f32), f32)>,
}

fn inside(a: &Area, (x, y): (f32, f32)) -> bool {
    x >= a.x && x < a.x + a.w && y >= a.y && y < a.y + a.h
}

/// Настройки функции.
fn settings_of(m: Module) -> impl Iterator<Item = usize> {
    (0..OPTIONS.len()).filter(move |i| OPTIONS[*i].module == Some(m))
}

fn kind(i: usize) -> Target {
    let o = &OPTIONS[i];
    if o.values == options::COLORS {
        Target::Swatches(i)
    } else if o.values.len() == 2 || matches!(o.key, "style" | "time" | "mode" | "view") {
        Target::Cycle(i)
    } else {
        Target::Slider(i)
    }
}

fn height_of(target: Target) -> f32 {
    match target {
        Target::Slider(_) => 17.0,
        Target::Swatches(_) => 21.0,
        _ => ROW,
    }
}

/// Прямоугольник со скруглёнными углами.
pub fn rounded(c: &mut Canvas, x: f32, y: f32, w: f32, h: f32, color: u32) {
    let r = 3.0_f32.min(h / 2.0);
    c.fill(x, y + r, w, h - r * 2.0, color);
    let p = |x, y| Point { x, y };
    for (top, bottom, a, b) in [(y, y + r, r, 0.0), (y + h - r, y + h, 0.0, r)] {
        c.out.push(Shape::Quad(QuadShape {
            corners: (p(x + a, top), p(x + w - a, top), p(x + w - b, bottom), p(x + b, bottom)),
            color,
        }));
    }
}

/// Обрезает текст по ширине.
fn fit(text: &str, width: f32) -> String {
    let mut text = text.to_string();
    while render::text_width(&text) > width && text.pop().is_some() {}
    text
}

fn column(w: f32) -> f32 {
    ((w - 8.0 - GAP * (PANELS - 1) as f32) / PANELS as f32).floor().clamp(58.0, 98.0)
}

impl Menu {
    /// Видимость меню с учётом открытия и закрытия.
    pub fn shown(&self) -> f32 {
        1.0 - (1.0 - self.anim).powi(3)
    }

    pub fn show(&mut self, w: f32, h: f32) {
        self.open = true;
        self.turn = 0.0;
        self.side = 0.0;
        self.cursor = (w / 2.0, h / 2.0);
        self.soft = self.cursor;
        self.last = None;
        self.drag = None;
        self.confirm = None;
        self.profiles = Config::profiles();
        self.load_layout();
    }

    pub fn close(&mut self) {
        self.open = false;
        self.drag = None;
        let text: String = self
            .panels
            .iter()
            .map(|p| {
                let (x, y) = p.at.unwrap_or((-1.0, -1.0));
                format!("{x} {y} {}\n", u8::from(p.closed))
            })
            .collect();
        let _ = storage::set(LAYOUT, text.as_bytes());
    }

    fn load_layout(&mut self) {
        let Some(text) = storage::get(LAYOUT).and_then(|b| String::from_utf8(b).ok()) else {
            return;
        };
        for (panel, line) in self.panels.iter_mut().zip(text.lines()) {
            let mut p = line.split(' ').map(|v| v.parse::<f32>().unwrap_or(-1.0));
            let (x, y) = (p.next().unwrap_or(-1.0), p.next().unwrap_or(-1.0));
            panel.at = (x >= 0.0 && y >= 0.0).then_some((x, y));
            panel.closed = p.next() == Some(1.0);
            panel.rolled = if panel.closed { 1.0 } else { 0.0 };
            panel.soft = panel.at;
        }
    }

    pub fn age(&mut self, seconds: f32) {
        let step = seconds * 5.0;
        self.anim = if self.open { (self.anim + step).min(1.0) } else { (self.anim - step).max(0.0) };
        self.turn = (self.turn + seconds * 5.0).min(1.0);
        let tab = PAGES.iter().position(|p| p.0 == self.page).unwrap_or(0) as f32;
        self.tab = anim::toward(self.tab, tab, 18.0, seconds);
        self.hover_time += seconds;
        if let Some((_, age)) = &mut self.ripple {
            *age += seconds;
        }
        if self.ripple.is_some_and(|r| r.1 > 0.3) {
            self.ripple = None;
        }
        for panel in &mut self.panels {
            let goal = if panel.closed { 1.0 } else { 0.0 };
            panel.rolled = if panel.rolled < goal {
                (panel.rolled + seconds * 5.0).min(goal)
            } else {
                (panel.rolled - seconds * 5.0).max(goal)
            };
            panel.lag = anim::toward(panel.lag, 0.0, 16.0, seconds);
            if let (Some(at), Some(soft)) = (panel.at, panel.soft) {
                panel.soft = Some((
                    anim::toward(soft.0, at.0, 22.0, seconds),
                    anim::toward(soft.1, at.1, 22.0, seconds),
                ));
            } else {
                panel.soft = panel.at;
            }
        }
        for m in &self.expanded {
            if !self.open_part.iter().any(|p| p.0 == *m) {
                self.open_part.push((*m, 0.0));
            }
        }
        for (m, part) in &mut self.open_part {
            let step = seconds * 7.0;
            *part = if self.expanded.contains(m) { (*part + step).min(1.0) } else { (*part - step).max(0.0) };
        }
        self.open_part.retain(|p| p.1 > 0.0 || self.expanded.contains(&p.0));
        self.soft.0 = anim::toward(self.soft.0, self.cursor.0, 30.0, seconds);
        self.soft.1 = anim::toward(self.soft.1, self.cursor.1, 30.0, seconds);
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

    fn panel_at(&self, i: usize, w: f32, h: f32) -> (f32, f32) {
        let col = column(w);
        let total = col * PANELS as f32 + GAP * (PANELS - 1) as f32;
        let default = (((w - total) / 2.0).floor() + i as f32 * (col + GAP), 8.0);
        let (x, y) = self.panels[i].soft.or(self.panels[i].at).unwrap_or(default);
        (x.clamp(0.0, (w - col).max(0.0)), y.clamp(0.0, (h - BAR - HEADER - 8.0).max(0.0)))
    }

    /// Строки окна: что в нём и какой высоты.
    fn rows(&self, i: usize) -> Vec<(Target, f32)> {
        let mut rows = Vec::new();
        for m in Module::GROUPS[i].1 {
            rows.push((Target::Module(*m), ROW));
            // Настройки выезжают по одной, пока идёт раскрытие.
            if let Some((_, part)) = self.open_part.iter().find(|p| p.0 == *m) {
                let list: Vec<Target> = settings_of(*m).map(kind).chain([Target::Bind(*m)]).collect();
                let total: f32 = list.iter().map(|t| height_of(*t)).sum();
                let mut left = total * part * part * (3.0 - 2.0 * part);
                for target in list {
                    let height = height_of(target);
                    if left < height {
                        break;
                    }
                    left -= height;
                    rows.push((target, height));
                }
            }
        }
        rows
    }

    /// Всё нажимаемое на странице и фоны окон.
    fn layout(&self, w: f32, h: f32) -> (Vec<Area>, Vec<(f32, f32, f32, f32)>) {
        let mut out = Vec::new();
        let mut back = Vec::new();
        let mut part: Vec<(f32, f32, f32, f32, Target, f32)> = Vec::new();
        let mut add = |x, y, w, h, target| out.push(Area { x, y, w, h, target, alpha: 1.0 });
        match self.page {
            Page::Gui => {
                let col = column(w);
                for i in 0..PANELS {
                    let (x, y) = self.panel_at(i, w, h);
                    add(x, y, col, HEADER, Target::Header(i));
                    let panel = self.panels[i];
                    if panel.rolled >= 1.0 {
                        back.push((x, y, col, HEADER));
                        continue;
                    }
                    let rows = self.rows(i);
                    let room = h - BAR - 6.0 - y - HEADER;
                    let total: f32 = rows.iter().map(|r| r.1).sum();
                    let scrolls = total > room;
                    let room = if scrolls { room - 11.0 } else { room };
                    // Сворачивание плавно уменьшает высоту.
                    let open = 1.0 - panel.rolled * panel.rolled * (3.0 - 2.0 * panel.rolled);
                    let room = room.min(total) * open;
                    let skip = panel.scroll.min(rows.len().saturating_sub(1));
                    let mut ry = y + HEADER;
                    for (target, height) in rows.into_iter().skip(skip) {
                        let left = y + HEADER + room - ry;
                        if left < 2.0 {
                            break;
                        }
                        if height > left {
                            // Крайняя строка проявляется, пока окно растёт.
                            if open < 1.0 {
                                part.push((x, ry, col, height, target, left / height));
                                ry += left;
                            }
                            break;
                        }
                        add(x, ry, col, height, target);
                        ry += height;
                    }
                    if scrolls && open >= 1.0 {
                        add(x, ry, col / 2.0, 11.0, Target::Scroll(i, -3));
                        add(x + col / 2.0, ry, col / 2.0, 11.0, Target::Scroll(i, 3));
                        ry += 11.0;
                    }
                    back.push((x, y, col, ry - y + 3.0));
                }
            }
            Page::Themes => {
                let width = 380.0_f32.min(w - 8.0);
                let (x, y) = (((w - width) / 2.0).floor(), 10.0);
                let card = ((width - 8.0) / 5.0).floor();
                for i in 0..THEMES.len() {
                    let (cx, cy) = (x + 4.0 + (i % 5) as f32 * card, y + HEADER + (i / 5) as f32 * 30.0);
                    add(cx, cy, card - 4.0, 26.0, Target::Theme(i));
                }
                let mut ry = y + HEADER + 94.0;
                let half = (width / 2.0).floor();
                for (n, key) in ["alpha", "fov", "view"].into_iter().enumerate() {
                    if let Some(i) = Config::find(None, key) {
                        let target = kind(i);
                        add(x + (n % 2) as f32 * half + 4.0, ry, half - 8.0, height_of(target), target);
                        if n % 2 == 1 {
                            ry += 20.0;
                        }
                    }
                }
                add(x + half + 4.0, ry, half - 8.0, ROW + 2.0, Target::ResetPanels);
                back.push((x, y, width, ry - y + 22.0));
            }
            Page::Configs => {
                let width = 300.0_f32.min(w - 8.0);
                let (x, mut y) = (((w - width) / 2.0).floor(), 8.0);
                let top = y;
                y += HEADER;
                let quarter = ((width - 8.0) / 4.0).floor();
                for i in 0..PRESETS.len() {
                    add(x + 4.0 + i as f32 * quarter, y, quarter - 3.0, ROW + 1.0, Target::Preset(i));
                }
                y += ROW + 6.0;
                for i in 0..self.profiles.len() {
                    let bx = x + width - 4.0;
                    add(bx - 132.0, y, 42.0, ROW, Target::Load(i));
                    add(bx - 88.0, y, 42.0, ROW, Target::Save(i));
                    add(bx - 44.0, y, 44.0, ROW, Target::Delete(i));
                    y += ROW + 3.0;
                }
                if self.profiles.len() < MAX_PROFILES {
                    add(x + 4.0, y, width - 8.0, ROW + 1.0, Target::New);
                    y += ROW + 4.0;
                }
                back.push((x, top, width, y - top + 3.0));
            }
            Page::Hud => {
                add(w / 2.0 - 45.0, h - BAR - 22.0, 90.0, ROW + 1.0, Target::ResetHud);
            }
        }
        let width = 330.0_f32.min(w - 8.0);
        let x = ((w - width) / 2.0).floor();
        let buttons = PAGES
            .iter()
            .map(|p| Target::Page(p.0))
            .chain([Target::AllOff, Target::Close]);
        let step = (width / 6.0).floor();
        for (i, target) in buttons.enumerate() {
            add(x + i as f32 * step, h - BAR - 2.0, step - 3.0, BAR, target);
        }
        out.extend(part.into_iter().map(|(x, y, w, h, target, alpha)| Area { x, y, w, h, target, alpha }));
        (out, back)
    }

    fn element_area(&self, cfg: &Config, i: usize, w: f32, h: f32) -> Area {
        let (_, bw, bh, dx, dy) = BOXES[i];
        let (fx, fy) = cfg.hud[i].unwrap_or((dx, dy));
        Area {
            x: fx * (w - bw),
            y: fy * (h - bh),
            w: bw,
            h: bh,
            target: Target::Element(i),
            alpha: 1.0,
        }
    }

    fn areas(&self, cfg: &Config, w: f32, h: f32) -> (Vec<Area>, Vec<(f32, f32, f32, f32)>) {
        let (mut areas, back) = self.layout(w, h);
        if self.page == Page::Hud {
            // Кнопки важнее блоков, поэтому блоки идут после.
            areas.extend((0..ELEMENTS.len()).map(|i| self.element_area(cfg, i, w, h)));
        }
        (areas, back)
    }

    fn scroll(&mut self, panel: usize, by: i32) {
        let last = self.rows(panel).len().saturating_sub(4);
        let p = &mut self.panels[panel];
        let before = p.scroll;
        p.scroll = p.scroll.saturating_add_signed(by as isize).min(last);
        p.lag += p.scroll as f32 - before as f32;
    }

    /// Колесо: прокрутка окна под курсором.
    /// Запоминает, что под курсором: для плавной подсветки и подсказки.
    pub fn track(&mut self, cfg: &Config, w: f32, h: f32) {
        let (areas, _) = self.areas(cfg, w, h);
        let now = areas.iter().find(|a| inside(a, self.cursor)).map(|a| a.target);
        if now != self.hover {
            self.hover = now;
            self.hover_time = 0.0;
        }
    }

    pub fn wheel(&mut self, amount: f32, w: f32, h: f32) {
        if self.page != Page::Gui {
            return;
        }
        let (_, back) = self.layout(w, h);
        let (cx, cy) = self.cursor;
        for (i, (x, y, bw, bh)) in back.into_iter().enumerate().take(PANELS) {
            if cx >= x && cx < x + bw && cy >= y && cy < y + bh {
                self.scroll(i, if amount > 0.0 { -1 } else { 1 });
            }
        }
    }

    /// Пока атака зажата: тащим окно, ползунок или HUD-блок.
    /// Возвращает true, когда перетаскивание закончилось.
    pub fn drag(&mut self, cfg: &mut Config, down: bool, w: f32, h: f32) -> bool {
        if !down {
            return self.drag.take().is_some();
        }
        let Some((target, dx, dy)) = self.drag else { return false };
        let (cx, cy) = self.cursor;
        match target {
            Target::Header(i) => self.panels[i].at = Some((cx - dx, cy - dy)),
            Target::Slider(i) => {
                // dx — левый край дорожки, dy — её ширина.
                let part = ((cx - dx) / dy.max(1.0)).clamp(0.0, 1.0);
                cfg.set(i, (part * (OPTIONS[i].values.len() - 1) as f32).round() as usize);
            }
            Target::Element(i) => {
                let (_, bw, bh, ..) = BOXES[i];
                cfg.hud[i] = Some((
                    ((cx - dx) / (w - bw)).clamp(0.0, 1.0),
                    ((cy - dy) / (h - bh)).clamp(0.0, 1.0),
                ));
            }
            _ => {}
        }
        false
    }

    /// Нажатие; `secondary` — кнопка использования (ПКМ).
    pub fn click(&mut self, cfg: &mut Config, w: f32, h: f32, secondary: bool) -> Click {
        let (areas, _) = self.areas(cfg, w, h);
        let cursor = self.cursor;
        let Some(a) = areas.iter().find(|a| inside(a, cursor)) else {
            return Click::None;
        };
        let confirm = self.confirm.take();
        self.ripple = Some((cursor, 0.0));
        let report = |r: Result<String, String>| Click::Message(r.unwrap_or_else(|e| e));
        match a.target {
            Target::Header(i) => {
                if secondary {
                    self.panels[i].closed = !self.panels[i].closed;
                } else {
                    self.drag = Some((a.target, cursor.0 - a.x, cursor.1 - a.y));
                }
            }
            Target::Module(m) => {
                if secondary {
                    match self.expanded.iter().position(|e| *e == m) {
                        Some(i) => {
                            self.expanded.remove(i);
                        }
                        None => self.expanded.push(m),
                    }
                } else {
                    cfg.toggle(m);
                    let state = if cfg.is_on(m) { "ON" } else { "OFF" };
                    return Click::Message(format!("{} {state}", m.title()));
                }
            }
            Target::Cycle(i) => {
                if OPTIONS[i].module.is_none() && OPTIONS[i].key == "view" {
                    self.view = (self.view + 1) % 3;
                } else {
                    cfg.step(i, secondary);
                }
            }
            Target::Slider(i) => {
                if secondary {
                    cfg.set(i, usize::from(OPTIONS[i].default));
                } else {
                    self.drag = Some((a.target, a.x + 5.0, a.w - 10.0));
                    self.drag(cfg, true, w, h);
                }
            }
            Target::Swatches(i) => {
                let n = options::COLORS.len();
                let at = ((cursor.0 - a.x - 4.0) / ((a.w - 8.0) / n as f32)).floor();
                if cursor.1 >= a.y + 10.0 {
                    cfg.set(i, at.clamp(0.0, (n - 1) as f32) as usize);
                } else {
                    cfg.step(i, secondary);
                }
            }
            Target::Bind(m) => {
                let n = &mut cfg.binds[m as usize];
                *n = (*n + if secondary { BINDS } else { 1 }) % (BINDS + 1);
            }
            Target::Scroll(i, by) => self.scroll(i, by),
            Target::Page(page) => {
                if self.page != page {
                    let at = |p: Page| PAGES.iter().position(|n| n.0 == p).unwrap_or(0);
                    self.side = if at(page) > at(self.page) { 1.0 } else { -1.0 };
                    self.turn = 0.0;
                }
                self.page = page;
            }
            Target::Theme(i) => cfg.set_global("theme", i),
            Target::Load(i) => {
                if let Some(name) = self.profiles.get(i) {
                    return report(cfg.load_profile(name));
                }
            }
            Target::Save(i) => {
                if let Some(name) = self.profiles.get(i) {
                    return report(cfg.save_profile(name));
                }
            }
            Target::Delete(i) => {
                if confirm != Some(i) {
                    self.confirm = Some(i);
                } else if let Some(name) = self.profiles.get(i) {
                    let reply = Config::delete_profile(name);
                    self.profiles = Config::profiles();
                    return report(reply);
                }
            }
            Target::New => {
                let reply = cfg.new_profile();
                self.profiles = Config::profiles();
                return report(reply);
            }
            Target::Preset(i) => {
                cfg.preset(i);
                return Click::Message(format!("Набор {}", PRESETS[i].0));
            }
            Target::Element(i) => {
                if secondary {
                    cfg.hud[i] = None;
                } else {
                    self.drag = Some((a.target, cursor.0 - a.x, cursor.1 - a.y));
                }
            }
            Target::ResetHud => cfg.hud = [None; ELEMENTS.len()],
            Target::ResetPanels => self.panels = [Panel::default(); PANELS],
            Target::AllOff => cfg.disable_all(),
            Target::Close => return Click::Close,
        }
        Click::None
    }

    pub fn draw(&self, c: &mut Canvas, cfg: &Config, w: f32, h: f32) {
        // Открытие и закрытие целиком делает draw.rs, здесь — смена вкладок.
        let ease = 1.0 - (1.0 - self.turn).powi(3);
        let slide = 0.0;
        let shift = (1.0 - ease) * 60.0 * self.side;
        let (areas, back) = self.areas(cfg, w, h);
        let hover = areas.iter().find(|a| inside(a, self.cursor));
        let (_, bg, _, ink) = cfg.theme();
        let accent = 0xFF00_0000 | c.accent;
        let panel = bg | 232 << 24;
        let soft = ink | 0x2000_0000;
        let dim = ink | 0x9000_0000;
        // Текст поверх акцента: чёрный на светлом, белый на тёмном.
        let luma = ((c.accent >> 16 & 255) * 3 + (c.accent >> 8 & 255) * 6 + (c.accent & 255)) / 10;
        let on_accent = if luma > 140 { 0xFF10_1010 } else { 0xFFFF_FFFF };

        c.fill(0.0, 0.0, w, h, 110 << 24);
        let page_mark = c.out.len();
        for (i, (x, y, bw, bh)) in back.iter().copied().enumerate() {
            rounded(c, x, y + slide, bw, bh, panel);
            let title = match self.page {
                Page::Gui => Module::GROUPS[i].0,
                Page::Themes => "THEMES",
                _ => "CONFIGS",
            };
            let tw = render::text_width(title);
            c.text(x + ((bw - tw) / 2.0).floor(), y + slide + 4.0, title, 0xFF00_0000 | ink);
            c.fill(x + 6.0, y + slide + HEADER - 2.0, bw - 12.0, 1.0, accent);
        }
        if self.page == Page::Configs
            && let Some((x, ..)) = back.first().copied()
        {
            for (i, name) in self.profiles.iter().enumerate() {
                let y = 8.0 + HEADER + ROW + 6.0 + i as f32 * (ROW + 3.0);
                c.text(x + 8.0, y + slide + 3.0, name, 0xFF00_0000 | ink);
            }
        }
        if self.page == Page::Hud {
            let hint = "Тащи блоки зажатой атакой, ПКМ — вернуть на место";
            c.text((w - render::text_width(hint)) / 2.0, 30.0, hint, 0xFFFF_FFFF);
        }

        for a in &areas {
            // Нижняя панель со вкладками рисуется отдельно и не въезжает.
            if matches!(a.target, Target::Page(_) | Target::AllOff | Target::Close) {
                continue;
            }
            let mark = c.out.len();
            let over = hover.is_some_and(|o| o.x == a.x && o.y == a.y && o.target == a.target);
            let y = a.y + slide;
            let text = 0xFF00_0000 | ink;
            let button = |c: &mut Canvas, label: &str, active: bool| {
                rounded(c, a.x, y, a.w, a.h, if active { accent } else { panel });
                if over && !active {
                    rounded(c, a.x, y, a.w, a.h, ink | 0x4000_0000);
                }
                let label = fit(label, a.w - 4.0);
                let tw = render::text_width(&label);
                let color = if active { on_accent } else { text };
                c.text(a.x + ((a.w - tw) / 2.0).floor(), y + ((a.h - 8.0) / 2.0).floor(), &label, color);
            };
            match a.target {
                Target::Header(i) => {
                    let mark = if self.panels[i].closed { "+" } else { "-" };
                    c.text(a.x + a.w - 9.0, y + 4.0, mark, dim);
                }
                Target::Module(m) => {
                    let on = cfg.is_on(m);
                    let level = cfg.level(m);
                    if level > 0.0 {
                        // Подсветка растекается слева направо.
                        let width = 6.0 + (a.w - 10.0) * level;
                        let alpha = (level.sqrt() * 255.0) as u32;
                        rounded(c, a.x + 2.0, y, width, a.h - 1.0, alpha << 24 | c.accent);
                    }
                    if over {
                        let k = (self.hover_time * 8.0).min(1.0);
                        let glow = ink | ((k * 48.0) as u32) << 24;
                        c.fill(a.x + 2.0, y, (a.w - 4.0) * k, a.h - 1.0, glow);
                    }
                    let color = if on { on_accent } else { dim };
                    c.text(a.x + 6.0, y + 2.0, &fit(m.title(), a.w - 16.0), color);
                    let mark = if self.expanded.contains(&m) { "-" } else { "+" };
                    c.text(a.x + a.w - 9.0, y + 2.0, mark, color);
                }
                Target::Cycle(i) => {
                    let o = &OPTIONS[i];
                    c.fill(a.x + 4.0, y, a.w - 8.0, a.h - 1.0, soft);
                    if over {
                        c.fill(a.x + 4.0, y, a.w - 8.0, a.h - 1.0, soft);
                    }
                    let value = if o.module.is_none() && o.key == "view" {
                        o.values[self.view]
                    } else {
                        o.values[usize::from(cfg.opts[i])]
                    };
                    let label = format!("{}: {value}", o.label);
                    let label = if render::text_width(&label) > a.w - 12.0 { value } else { &label };
                    c.text(a.x + 7.0, y + 2.0, &fit(label, a.w - 12.0), text);
                }
                Target::Slider(i) => {
                    let o = &OPTIONS[i];
                    let n = usize::from(cfg.opts[i]);
                    let value = o.values[n];
                    let vw = render::text_width(value);
                    c.fill(a.x + 4.0, y, a.w - 8.0, a.h - 1.0, soft);
                    c.text(a.x + 6.0, y + 2.0, &fit(o.label, a.w - 16.0 - vw), dim);
                    c.text(a.x + a.w - 6.0 - vw, y + 2.0, value, text);
                    let (tx, tw) = (a.x + 5.0, a.w - 10.0);
                    let part = n as f32 / (o.values.len() - 1) as f32;
                    c.fill(tx, y + 12.0, tw, 2.0, ink | 0x5000_0000);
                    c.fill(tx, y + 12.0, tw * part, 2.0, accent);
                    rounded(c, tx + tw * part - 2.0, y + 10.0, 5.0, 6.0, accent);
                }
                Target::Swatches(i) => {
                    let n = usize::from(cfg.opts[i]);
                    c.fill(a.x + 4.0, y, a.w - 8.0, a.h - 1.0, soft);
                    let label = format!("{}: {}", OPTIONS[i].label, options::COLORS[n]);
                    c.text(a.x + 6.0, y + 2.0, &fit(&label, a.w - 10.0), dim);
                    let step = (a.w - 8.0) / options::COLORS.len() as f32;
                    for k in 0..options::COLORS.len() {
                        let sx = a.x + 4.0 + k as f32 * step;
                        if k == n {
                            c.fill(sx, y + 11.0, step, 8.0, text);
                        }
                        let rgb = options::rgb(k, c.accent, self.anim);
                        c.fill(sx + 1.0, y + 12.0, step - 2.0, 6.0, 0xFF00_0000 | rgb);
                    }
                }
                Target::Bind(m) => {
                    c.fill(a.x + 4.0, y, a.w - 8.0, a.h - 1.0, soft);
                    let n = cfg.binds[m as usize];
                    let label = if n == 0 { "Bind: -".to_string() } else { format!("Bind: key {n}") };
                    c.text(a.x + 7.0, y + 2.0, &label, if over { text } else { dim });
                }
                Target::Scroll(_, by) => {
                    if over {
                        c.fill(a.x, y, a.w, a.h, soft);
                    }
                    let label = if by < 0 { "up" } else { "down" };
                    c.text(a.x + (a.w - render::text_width(label)) / 2.0, y + 2.0, label, dim);
                }
                // Нижняя панель рисуется после цикла.
                Target::Page(_) | Target::AllOff | Target::Close => {}
                Target::Theme(i) => {
                    let (name, bg, ac, fg) = THEMES[i];
                    let ac = if ac == 0 { options::rainbow(0.3) } else { ac };
                    if i == cfg.global("theme") || over {
                        rounded(c, a.x - 1.0, y - 1.0, a.w + 2.0, a.h + 2.0, accent);
                    }
                    rounded(c, a.x, y, a.w, a.h, 0xFF00_0000 | bg);
                    let label = fit(name, a.w - 4.0);
                    c.text(a.x + (a.w - render::text_width(&label)) / 2.0, y + 5.0, &label, 0xFF00_0000 | fg);
                    c.fill(a.x + 6.0, y + 17.0, a.w - 12.0, 4.0, 0xFF00_0000 | ac);
                }
                Target::Load(_) => button(c, "Load", false),
                Target::Save(_) => button(c, "Save", false),
                Target::Delete(i) => {
                    button(c, if self.confirm == Some(i) { "Sure?" } else { "Delete" }, false);
                }
                Target::New => button(c, "+ New config", false),
                Target::Preset(i) => button(c, PRESETS[i].0, false),
                Target::Element(i) => {
                    c.fill(a.x, y, a.w, a.h, if over { soft | 0x4000_0000 } else { panel });
                    c.fill(a.x, y, a.w, 1.0, accent);
                    c.text(a.x + 3.0, y + 3.0, &fit(BOXES[i].0, a.w - 6.0), text);
                }
                Target::ResetHud => button(c, "Reset HUD", false),
                Target::ResetPanels => button(c, "Reset windows", false),
            }
            // Прокрутка догоняет плавно.
            if self.page == Page::Gui
                && !matches!(a.target, Target::Header(_) | Target::Scroll(..))
            {
                let col = column(w);
                let lag = self
                    .panels
                    .iter()
                    .enumerate()
                    .find(|(i, _)| (self.panel_at(*i, w, h).0 - a.x).abs() < col / 2.0)
                    .map_or(0.0, |(_, p)| p.lag);
                c.fade(mark, a.alpha * (1.0 - lag.abs() * 0.15).max(0.3), 0.0, (lag * 3.0).clamp(-9.0, 9.0));
            }
        }
        // Всё, что принадлежит странице, въезжает сбоку.
        c.fade(page_mark, ease, shift, 0.0);

        // Нижняя панель: подсветка переезжает между вкладками.
        let tabs: Vec<&Area> = areas
            .iter()
            .filter(|a| matches!(a.target, Target::Page(_) | Target::AllOff | Target::Close))
            .collect();
        for a in &tabs {
            rounded(c, a.x, a.y, a.w, a.h, panel);
        }
        if let (Some(first), Some(second)) = (tabs.first(), tabs.get(1)) {
            let x = first.x + (second.x - first.x) * self.tab;
            rounded(c, x, first.y, first.w, first.h, accent);
        }
        for a in &tabs {
            let over = hover.is_some_and(|o| o.target == a.target);
            let (name, active) = match a.target {
                Target::Page(p) => (PAGES.iter().find(|n| n.0 == p).map_or("", |n| n.1), p == self.page),
                Target::AllOff => ("Disable all", false),
                _ => ("Close", false),
            };
            if over && !active {
                rounded(c, a.x, a.y, a.w, a.h, ink | 0x4000_0000);
            }
            let label = fit(name, a.w - 4.0);
            let color = if active { on_accent } else { 0xFF00_0000 | ink };
            c.text(a.x + ((a.w - render::text_width(&label)) / 2.0).floor(), a.y + 4.0, &label, color);
        }
        // Волна от нажатия.
        if let Some(((rx, ry), age)) = self.ripple {
            let t = age / 0.3;
            let r = 3.0 + t * 12.0;
            let color = c.accent | (((1.0 - t) * 220.0) as u32) << 24;
            let at = |i: i32| {
                let (sin, cos) = (i as f32 * std::f32::consts::TAU / 16.0).sin_cos();
                (rx + cos * r, ry + sin * r)
            };
            for i in 0..16 {
                effects::line(c, at(i), at(i + 1), 1.5, color);
            }
        }

        // Подсказка к функции под курсором.
        if let Some(Target::Module(m)) = hover.map(|a| a.target) {
            let mark = c.out.len();
            let about = m.about();
            let tw = render::text_width(about) + 10.0;
            let tx = (self.cursor.0 + 10.0).min(w - tw - 2.0);
            let ty = (self.cursor.1 + 12.0).min(h - 16.0);
            rounded(c, tx, ty, tw, 14.0, 0xFF00_0000 | bg);
            c.text(tx + 5.0, ty + 3.0, about, 0xFF00_0000 | ink);
            // Чуть погодя после наведения.
            let a = ((self.hover_time - 0.25) * 6.0).clamp(0.0, 1.0);
            c.fade(mark, a, 0.0, (1.0 - a) * 4.0);
        }

        let (cx, cy) = self.soft;
        for (color, o) in [(0xFF00_0000, 1.0), (0xFFFF_FFFF, 0.0)] {
            let p = |x: f32, y: f32| Point { x: cx + x, y: cy + y };
            c.out.push(Shape::Quad(QuadShape {
                corners: (p(-o, -o * 2.0), p(8.0 + o * 2.0, 6.0 + o), p(3.0, 6.0 + o), p(-o, 10.0 + o * 2.0)),
                color,
            }));
        }
    }
}
