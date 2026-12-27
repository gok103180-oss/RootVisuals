//! Меню на кнопках игры: мир за ним не крутится, нажимается пальцем.
use crate::config::{Anchor, CROSSES, Config, MOVABLE, Module};
use horizon_mod_sdk::{
    render,
    ui::{ButtonWidget, Widget},
};

pub const SLOTS: u32 = 3;

// Номера кнопок. Функции занимают 0..100.
const GROUP: u32 = 100;
const CONFIGS: u32 = 110;
const SETTINGS: u32 = 111;
const BACK: u32 = 112;
const NEXT: u32 = 113;
const ALL_OFF: u32 = 114;
const SAVE: u32 = 200;
const LOAD: u32 = 210;
const THEME: u32 = 300;
const ALPHA: u32 = 301;
const CROSS: u32 = 302;
const SIZE: u32 = 303;
const GAP: u32 = 304;
const ZOOM: u32 = 305;
const FOV: u32 = 306;
const PLACE: u32 = 310;

#[derive(Default, Clone, Copy, PartialEq)]
enum Page {
    #[default]
    Main,
    Group(usize),
    Configs,
    Settings,
}

#[derive(Default)]
pub struct Menu {
    page: Page,
    scroll: usize,
}

fn button(id: u32, label: impl Into<String>) -> Widget {
    Widget::Button(ButtonWidget {
        id,
        label: label.into(),
    })
}

/// Сколько кнопок влезает на экран.
fn rows() -> usize {
    let (_, h) = render::gui_size();
    (((h - 68.0) / 26.0).floor() as usize).clamp(3, 12)
}

fn next(value: f32, steps: &[f32]) -> f32 {
    steps.iter().copied().find(|s| *s > value).unwrap_or(steps[0])
}

impl Menu {
    pub fn home(&mut self) {
        *self = Menu::default();
    }

    fn items(&self, cfg: &Config) -> Vec<Widget> {
        match self.page {
            Page::Main => {
                let mut list: Vec<Widget> = Module::GROUPS
                    .iter()
                    .enumerate()
                    .map(|(i, (name, mods))| {
                        let on = mods.iter().filter(|m| cfg.is_on(**m)).count();
                        button(GROUP + i as u32, format!("{name}  [{on}/{}]", mods.len()))
                    })
                    .collect();
                list.push(button(CONFIGS, "Configs"));
                list.push(button(SETTINGS, "Settings"));
                list.push(button(ALL_OFF, "Disable all"));
                list
            }
            Page::Group(i) => Module::GROUPS[i]
                .1
                .iter()
                .map(|m| {
                    let mark = if cfg.is_on(*m) { "[ON]" } else { "[  ]" };
                    button(*m as u32, format!("{mark} {}", m.title()))
                })
                .collect(),
            Page::Configs => {
                let mut list = Vec::new();
                for n in 1..=SLOTS {
                    let used = Config::exists(&format!("slot{n}"));
                    list.push(button(SAVE + n, format!("Save to slot {n}")));
                    list.push(button(
                        LOAD + n,
                        format!("Load slot {n}{}", if used { "" } else { " (empty)" }),
                    ));
                }
                list
            }
            Page::Settings => {
                let mut list = vec![
                    button(THEME, format!("Theme: {}", if cfg.white { "White" } else { "Black" })),
                    button(ALPHA, format!("Panel alpha: {}%", cfg.alpha)),
                    button(CROSS, format!("Crosshair: {}", cfg.cross)),
                    button(SIZE, format!("Crosshair size: {}", cfg.size)),
                    button(GAP, format!("Crosshair gap: {}", cfg.gap)),
                    button(ZOOM, format!("Zoom: x{}", cfg.zoom)),
                    button(FOV, format!("Game FOV: {}", cfg.fov)),
                ];
                for (i, name) in MOVABLE.iter().enumerate() {
                    list.push(button(
                        PLACE + i as u32,
                        format!("{name} position: {}", cfg.places[i].id()),
                    ));
                }
                list
            }
        }
    }

    pub fn title(&self) -> String {
        let page = match self.page {
            Page::Main => return "RootVisuals".into(),
            Page::Group(i) => Module::GROUPS[i].0,
            Page::Configs => "Configs",
            Page::Settings => "Settings",
        };
        format!("RootVisuals - {page}")
    }

    /// Текущая страница с кнопками листания.
    pub fn widgets(&self, cfg: &Config) -> Vec<Widget> {
        let items = self.items(cfg);
        let rows = rows();
        let back = self.page != Page::Main;
        if items.len() + usize::from(back) <= rows {
            let mut list = items;
            if back {
                list.push(button(BACK, "< Back"));
            }
            return list;
        }
        let per = (rows - 1 - usize::from(back)).max(1);
        let pages = items.len().div_ceil(per);
        let page = self.scroll % pages;
        let mut list: Vec<Widget> = items.into_iter().skip(page * per).take(per).collect();
        list.push(button(NEXT, format!("Page {}/{pages} >", page + 1)));
        if back {
            list.push(button(BACK, "< Back"));
        }
        list
    }

    /// Нажатие кнопки. Возвращает сообщение для уведомления.
    pub fn select(&mut self, id: u32, cfg: &mut Config) -> Option<String> {
        let open = |menu: &mut Menu, page| {
            menu.page = page;
            menu.scroll = 0;
        };
        match id {
            0..GROUP => {
                let m = *Module::ALL.get(id as usize)?;
                cfg.toggle(m);
                return Some(format!("{} {}", m.title(), if cfg.is_on(m) { "ON" } else { "OFF" }));
            }
            GROUP..CONFIGS => {
                let i = (id - GROUP) as usize;
                if i < Module::GROUPS.len() {
                    open(self, Page::Group(i));
                }
            }
            CONFIGS => open(self, Page::Configs),
            SETTINGS => open(self, Page::Settings),
            BACK => open(self, Page::Main),
            NEXT => self.scroll += 1,
            ALL_OFF => cfg.disable_all(),
            _ if (SAVE + 1..=SAVE + SLOTS).contains(&id) => {
                return cfg.save_profile(&format!("slot{}", id - SAVE)).ok();
            }
            _ if (LOAD + 1..=LOAD + SLOTS).contains(&id) => {
                return cfg
                    .load_profile(&format!("slot{}", id - LOAD))
                    .map_or_else(Some, Some);
            }
            THEME => cfg.white = !cfg.white,
            ALPHA => cfg.alpha = next(cfg.alpha as f32, &[0.0, 30.0, 50.0, 70.0, 85.0, 100.0]) as u32,
            CROSS => {
                let at = CROSSES.iter().position(|c| *c == cfg.cross).unwrap_or(0);
                cfg.cross = CROSSES[(at + 1) % CROSSES.len()].into();
            }
            SIZE => cfg.size = next(cfg.size, &[2.0, 3.0, 4.0, 6.0, 8.0, 10.0]),
            GAP => cfg.gap = next(cfg.gap, &[0.0, 2.0, 3.0, 5.0, 8.0]),
            ZOOM => cfg.zoom = next(cfg.zoom, &[2.0, 3.0, 4.0, 6.0, 8.0]),
            FOV => cfg.fov = next(cfg.fov, &[50.0, 60.0, 70.0, 80.0, 90.0, 100.0, 110.0]),
            _ => {
                let i = id.checked_sub(PLACE)? as usize;
                let place = cfg.places.get_mut(i)?;
                *place = Anchor::ALL[(*place as usize + 1) % Anchor::ALL.len()];
            }
        }
        None
    }
}
