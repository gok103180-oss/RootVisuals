//! Настройки: хранение и команды /rv.
use horizon_mod_sdk::storage;

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Module {
    Watermark,
    ModuleList,
    Fps,
    Coords,
    Direction,
    Speed,
    Time,
    Status,
    Item,
    Block,
    Keystrokes,
    Crosshair,
    HitMarker,
    LowHealth,
    Shake,
    Zoom,
    Minimap,
    JumpCircle,
    Trail,
    Particles,
    Compass,
    Chunk,
    Nether,
    Stats,
    Combo,
    DeathPoint,
    Waypoint,
    Damage,
    Cinema,
    FarTerrain,
}

impl Module {
    pub const ALL: [Module; 30] = [
        Module::Watermark,
        Module::ModuleList,
        Module::Fps,
        Module::Coords,
        Module::Direction,
        Module::Speed,
        Module::Time,
        Module::Status,
        Module::Item,
        Module::Block,
        Module::Keystrokes,
        Module::Crosshair,
        Module::HitMarker,
        Module::LowHealth,
        Module::Shake,
        Module::Zoom,
        Module::Minimap,
        Module::JumpCircle,
        Module::Trail,
        Module::Particles,
        Module::Compass,
        Module::Chunk,
        Module::Nether,
        Module::Stats,
        Module::Combo,
        Module::DeathPoint,
        Module::Waypoint,
        Module::Damage,
        Module::Cinema,
        Module::FarTerrain,
    ];

    /// Имя для команд.
    pub fn id(self) -> &'static str {
        [
            "watermark", "list", "fps", "coords", "direction", "speed", "time", "status", "item",
            "block", "keys", "crosshair", "hit", "lowhp", "shake", "zoom", "minimap", "jump",
            "trail", "particles", "compass", "chunk", "nether", "stats", "combo", "death", "waypoint", "damage", "cinema", "far",
        ][self as usize]
    }

    pub fn title(self) -> &'static str {
        [
            "Watermark", "Module List", "FPS", "Coords", "Direction", "Speed", "Time",
            "Status HUD", "Item HUD", "Block HUD", "Keystrokes", "Crosshair", "Hit Marker",
            "Low HP", "Hit Shake", "Zoom", "Minimap", "Jump Circle", "Trail", "Particles", "Compass", "Chunk", "Nether XZ", "Stats", "Click Combo", "Death Point", "Waypoint", "Damage Flash", "Cinema Bars", "Far Terrain",
        ][self as usize]
    }

    pub fn parse(s: &str) -> Option<Module> {
        Module::ALL.into_iter().find(|m| m.id() == s)
    }
}

#[derive(Clone, Copy, PartialEq, Debug, Default)]
pub enum Anchor {
    #[default]
    TopLeft,
    TopRight,
    BottomLeft,
    BottomRight,
    /// Под прицелом.
    Center,
}

impl Anchor {
    const IDS: [&str; 5] = ["tl", "tr", "bl", "br", "c"];
    const ALL: [Anchor; 5] = [
        Anchor::TopLeft,
        Anchor::TopRight,
        Anchor::BottomLeft,
        Anchor::BottomRight,
        Anchor::Center,
    ];
    fn parse(s: &str) -> Option<Anchor> {
        Anchor::IDS.iter().position(|a| *a == s).map(|i| Anchor::ALL[i])
    }
}

/// Блоки, которые можно двигать по углам.
pub const MOVABLE: [&str; 5] = ["info", "status", "item", "block", "keys"];

#[derive(Debug)]
pub struct Config {
    on: u32,
    pub white: bool,
    /// Непрозрачность плашек, 0..100.
    pub alpha: u32,
    pub name: String,
    /// plus, dot, square
    pub cross: String,
    pub size: f32,
    pub gap: f32,
    pub zoom: f32,
    /// Угол обзора из настроек игры, нужен для кольца и следа.
    pub fov: f32,
    pub places: [Anchor; 5],
}

impl Default for Config {
    fn default() -> Self {
        let off = [Module::Shake, Module::Minimap, Module::Cinema, Module::FarTerrain];
        let on = Module::ALL
            .iter()
            .filter(|m| !off.contains(m))
            .fold(0, |bits, m| bits | 1 << *m as u32);
        Config {
            on,
            white: false,
            alpha: 70,
            name: "RootVisuals".into(),
            cross: "plus".into(),
            size: 4.0,
            gap: 3.0,
            zoom: 4.0,
            fov: 70.0,
            places: [
                Anchor::TopLeft,
                Anchor::Center,
                Anchor::BottomRight,
                Anchor::TopRight,
                Anchor::BottomLeft,
            ],
        }
    }
}

impl Config {
    pub fn is_on(&self, m: Module) -> bool {
        self.on & (1 << m as u32) != 0
    }
    pub fn toggle(&mut self, m: Module) {
        self.on ^= 1 << m as u32;
    }

    pub fn load() -> Config {
        let mut cfg = Config::default();
        // Функции, появившиеся после сохранения, берут значение по умолчанию.
        let defaults = cfg.on;
        let mut known = 17;
        let text = storage::get("config").and_then(|v| String::from_utf8(v).ok());
        for line in text.unwrap_or_default().lines() {
            let Some((key, value)) = line.split_once('=') else {
                continue;
            };
            if key == "count" {
                known = value.parse().unwrap_or(known);
            } else if key == "on" {
                cfg.on = value.parse().unwrap_or(cfg.on);
            } else {
                let _ = command(&mut cfg, &format!("{key} {value}"));
            }
        }
        let old = (1u32 << known.min(31)) - 1;
        cfg.on = (cfg.on & old) | (defaults & !old);
        cfg
    }

    pub fn save(&self) {
        let mut text = format!(
            "on={}\ntheme={}\nalpha={}\nname={}\ncross={}\nsize={}\ngap={}\nzoom={}\n",
            self.on,
            if self.white { "white" } else { "black" },
            self.alpha,
            self.name,
            self.cross,
            self.size,
            self.gap,
            self.zoom,
        );
        text += &format!("fov={}\ncount={}\n", self.fov, Module::ALL.len());
        for (id, place) in MOVABLE.iter().zip(self.places) {
            text += &format!("pos={id} {}\n", Anchor::IDS[place as usize]);
        }
        let _ = storage::set("config", text.as_bytes());
    }
}

fn number(s: &str, min: f32, max: f32) -> Result<f32, String> {
    s.parse::<f32>()
        .ok()
        .filter(|n| (min..=max).contains(n))
        .ok_or_else(|| format!("Нужно число от {min} до {max}"))
}

/// Разбор `/rv <команда> <значение>`.
pub fn command(cfg: &mut Config, args: &str) -> Result<String, String> {
    let args = args.trim();
    let (cmd, value) = args.split_once(' ').unwrap_or((args, ""));
    let value = value.trim();
    match cmd {
        "help" => {
            return Ok("/rv | toggle <имя> | list | theme black/white | alpha 0-100 | name <текст> | cross plus/dot/square | size 1-12 | gap 0-10 | zoom 2-10 | fov 30-110 | pos <info/status/item/block/keys> <tl/tr/bl/br/c> | wp / wp off | reset".into());
        }
        "list" => {
            let names: Vec<&str> = Module::ALL.iter().map(|m| m.id()).collect();
            return Ok(names.join(", "));
        }
        "toggle" => {
            let m = Module::parse(value).ok_or("Нет такой функции: /rv list")?;
            cfg.toggle(m);
            return Ok(format!("{}: {}", m.title(), if cfg.is_on(m) { "ON" } else { "OFF" }));
        }
        "theme" => match value {
            "black" => cfg.white = false,
            "white" => cfg.white = true,
            _ => return Err("/rv theme black или white".into()),
        },
        "alpha" => cfg.alpha = number(value, 0.0, 100.0)? as u32,
        "name" if !value.is_empty() => cfg.name = value.chars().take(32).collect(),
        "cross" if ["plus", "dot", "square"].contains(&value) => cfg.cross = value.into(),
        "size" => cfg.size = number(value, 1.0, 12.0)?,
        "gap" => cfg.gap = number(value, 0.0, 10.0)?,
        "zoom" => cfg.zoom = number(value, 2.0, 10.0)?,
        "fov" => cfg.fov = number(value, 30.0, 110.0)?,
        "pos" => {
            let (id, place) = value.split_once(' ').ok_or("/rv pos status bl")?;
            let i = MOVABLE
                .iter()
                .position(|m| *m == id)
                .ok_or("Блоки: info, status, item, block, keys")?;
            cfg.places[i] = Anchor::parse(place.trim()).ok_or("Места: tl, tr, bl, br, c")?;
        }
        "reset" => *cfg = Config::default(),
        _ => return Err("Неизвестная команда: /rv help".into()),
    }
    Ok("Готово".into())
}
