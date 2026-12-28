//! Настройки, профили (конфиги) и команды /rv.
use crate::options::OPTIONS;
use horizon_mod_sdk::storage;

macro_rules! modules {
    ($($group:literal: { $($v:ident $id:literal $title:literal $about:literal,)* })*) => {
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum Module { $($($v,)*)* }

        impl Module {
            pub const ALL: &'static [Module] = &[$($(Module::$v,)*)*];
            /// Разделы меню.
            pub const GROUPS: &'static [(&'static str, &'static [Module])] =
                &[$(($group, &[$(Module::$v,)*]),)*];
            /// Имя для команд и сохранения.
            pub fn id(self) -> &'static str {
                match self { $($(Module::$v => $id,)*)* }
            }
            pub fn about(self) -> &'static str {
                match self { $($(Module::$v => $about,)*)* }
            }
            pub fn title(self) -> &'static str {
                match self { $($(Module::$v => $title,)*)* }
            }
        }
    };
}

modules! {
    "HUD": {
        Watermark "watermark" "Watermark" "Название в углу",
        ModuleList "list" "Module List" "Список включённых",
        Fps "fps" "FPS" "Кадры в секунду",
        Status "status" "Status HUD" "Здоровье и голод",
        Item "item" "Item HUD" "Предмет в руке",
        Block "block" "Block HUD" "Блок и дистанция",
        Keystrokes "keys" "Keystrokes" "Клавиши и CPS",
        Compass "compass" "Compass" "Компас сверху",
        Minimap "minimap" "Minimap" "Миникарта",
    }
    "INFO": {
        Coords "coords" "Coords" "Координаты",
        Direction "direction" "Direction" "Сторона света",
        Angles "angles" "Yaw / Pitch" "Углы взгляда",
        Speed "speed" "Speed" "Скорость",
        Time "time" "Time" "Время мира и сессии",
        Day "day" "Day Counter" "Номер дня",
        Chunk "chunk" "Chunk" "Координаты чанка",
        Nether "nether" "Nether XZ" "Пересчёт Ада",
        Stats "stats" "Stats" "Прыжки, смерти, путь",
        Combo "combo" "Crit Combo" "Серия критов",
    }
    "COMBAT": {
        Crosshair "crosshair" "Crosshair" "Свой прицел",
        HitMarker "hit" "Hit Marker" "Метка клика",
        HitBubble "bubble" "Hit Bubble" "Кольцо при ударе",
        Particles "particles" "Hit Particles" "Искры при ударе",
        Crit "crit" "Crit Effect" "Удар в падении",
        Cooldown "cooldown" "Cooldown" "Перезарядка удара",
        Shake "shake" "Hit Shake" "Тряска камеры",
        Zoom "zoom" "Zoom (C)" "Приближение",
        Scope "scope" "Scope Overlay" "Прицел зума",
    }
    "WORLD": {
        JumpCircle "jump" "Jump Circle" "Кольцо при прыжке",
        LandCircle "land" "Land Circle" "Волна при приземлении",
        Trail "trail" "Trail" "След за тобой",
        Footprints "steps" "Footprints" "Следы на земле",
        Orbit "orbit" "Orbit Aura" "Огни вокруг тебя",
        WorldParticles "world" "World Particles" "Снежинки",
        BlockOverlay "overlay" "Block Overlay" "Обводка блока",
        ChunkBorder "border" "Chunk Borders" "Границы чанка",
        Trajectory "trajectory" "Trajectory" "Дуга броска",
        FarTerrain "far" "Far Terrain" "Дальний ландшафт",
    }
    "SCREEN": {
        Damage "damage" "Damage Flash" "Вспышка урона",
        LowHealth "lowhp" "Low HP" "Рамка при низком HP",
        Vignette "vignette" "Vignette" "Тёмные края",
        Dim "dim" "Screen Dim" "Затемнение",
        Glow "glow" "Pulse Glow" "Пульсирующая рамка",
        Cinema "cinema" "Cinema Bars" "Киношные полосы",
        SpeedLines "lines" "Speed Lines" "Линии скорости",
        Hotbar "hotbar" "Hotbar Accent" "Полоска над хотбаром",
    }
    "UTILITY": {
        DeathPoint "death" "Death Point" "Где умер",
        Waypoint "waypoint" "Waypoint (B)" "Своя метка",
        Tracers "tracers" "Tracers" "Линии к меткам",
        FoodWarn "foodwarn" "Low Food" "Мало еды",
        Notify "notify" "Notifications" "Уведомления",
        ChatAlert "chatalert" "Chat Alert" "Твой ник в чате",
        Streamer "streamer" "Streamer Mode" "Прячет координаты",
        NightVision "night" "Night Vision" "Нужны читы",
        TimeChanger "timechange" "Time Changer" "Смена времени",
    }
}

impl Module {
    pub fn parse(s: &str) -> Option<Module> {
        Module::ALL.iter().copied().find(|m| m.id() == s)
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
    pub const IDS: [&str; 5] = ["tl", "tr", "bl", "br", "c"];
    pub const ALL: [Anchor; 5] = [
        Anchor::TopLeft,
        Anchor::TopRight,
        Anchor::BottomLeft,
        Anchor::BottomRight,
        Anchor::Center,
    ];
    pub fn id(self) -> &'static str {
        Anchor::IDS[self as usize]
    }
    fn parse(s: &str) -> Option<Anchor> {
        Anchor::IDS.iter().position(|a| *a == s).map(|i| Anchor::ALL[i])
    }
}

/// Блоки, которые можно двигать по углам.
pub const MOVABLE: [&str; 5] = ["info", "status", "item", "block", "keys"];
pub const CROSSES: [&str; 5] = ["plus", "dot", "square", "circle", "x"];

#[derive(Clone, Debug)]
pub struct Config {
    on: u64,
    pub white: bool,
    /// Непрозрачность плашек, 0..100.
    pub alpha: u32,
    pub name: String,
    pub nick: String,
    pub cross: String,
    pub size: f32,
    pub gap: f32,
    pub zoom: f32,
    /// Угол обзора из настроек игры, нужен для эффектов в мире.
    pub fov: f32,
    pub places: [Anchor; 5],
    /// Значения OPTIONS по порядку.
    pub opts: [u8; OPTIONS.len()],
}

impl Default for Config {
    /// Все функции выключены.
    fn default() -> Self {
        Config {
            opts: std::array::from_fn(|i| OPTIONS[i].default),
            on: 0,
            white: false,
            alpha: 70,
            name: "RootVisuals".into(),
            nick: String::new(),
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

/// Ключ текущих настроек (новый, чтобы после обновления всё было выключено).
const CURRENT: &str = "current";

impl Config {
    pub fn is_on(&self, m: Module) -> bool {
        self.on & (1 << m as u32) != 0
    }
    pub fn toggle(&mut self, m: Module) {
        self.on ^= 1 << m as u32;
    }
    fn find(module: Module, key: &str) -> Option<usize> {
        OPTIONS.iter().position(|o| o.module == module && o.key == key)
    }
    /// Номер выбранного значения настройки.
    pub fn opt(&self, module: Module, key: &str) -> usize {
        Config::find(module, key).map_or(0, |i| usize::from(self.opts[i]))
    }
    pub fn cycle(&mut self, i: usize) {
        if let Some(o) = OPTIONS.get(i) {
            self.opts[i] = (self.opts[i] + 1) % o.values.len() as u8;
        }
    }
    pub fn disable_all(&mut self) {
        self.on = 0;
    }

    /// Функции пишутся по именам, так конфиги переживают обновления.
    /// Снимок настроек для сравнения.
    pub fn clone_state(&self) -> String {
        self.text()
    }

    fn text(&self) -> String {
        let mut text = format!(
            "theme={}\nalpha={}\nname={}\nnick={}\ncross={}\nsize={}\ngap={}\nzoom={}\nfov={}\n",
            if self.white { "white" } else { "black" },
            self.alpha,
            self.name,
            self.nick,
            self.cross,
            self.size,
            self.gap,
            self.zoom,
            self.fov,
        );
        for (id, place) in MOVABLE.iter().zip(self.places) {
            text += &format!("pos={id} {}\n", place.id());
        }
        for (o, value) in OPTIONS.iter().zip(self.opts) {
            text += &format!("opt={}.{} {value}\n", o.module.id(), o.key);
        }
        for m in Module::ALL.iter().filter(|m| self.is_on(**m)) {
            text += &format!("on={}\n", m.id());
        }
        text
    }

    fn parse(text: &str) -> Config {
        let mut cfg = Config::default();
        for line in text.lines() {
            match line.split_once('=') {
                Some(("on", id)) => {
                    if let Some(m) = Module::parse(id) {
                        cfg.on |= 1 << m as u32;
                    }
                }
                Some(("opt", rest)) => {
                    let found = rest.split_once(' ').and_then(|(name, value)| {
                        let (id, key) = name.split_once('.')?;
                        let i = Config::find(Module::parse(id)?, key)?;
                        let value: u8 = value.parse().ok()?;
                        (usize::from(value) < OPTIONS[i].values.len()).then_some((i, value))
                    });
                    if let Some((i, value)) = found {
                        cfg.opts[i] = value;
                    }
                }
                Some((key, value)) => {
                    let _ = command(&mut cfg, &format!("{key} {value}"));
                }
                None => {}
            }
        }
        cfg
    }

    fn read(key: &str) -> Option<Config> {
        let text = String::from_utf8(storage::get(key)?).ok()?;
        Some(Config::parse(&text))
    }

    pub fn load() -> Config {
        Config::read(CURRENT).unwrap_or_default()
    }

    pub fn save(&self) {
        let _ = storage::set(CURRENT, self.text().as_bytes());
    }

    fn profile_key(name: &str) -> Result<String, String> {
        let good = |c: char| c.is_ascii_lowercase() || c.is_ascii_digit() || "_-".contains(c);
        if name.is_empty() || name.len() > 32 || !name.chars().all(good) {
            return Err("Имя конфига: a-z, 0-9, _ или -".into());
        }
        Ok(format!("cfg.{name}"))
    }

    pub fn exists(name: &str) -> bool {
        Config::profile_key(name).is_ok_and(|k| storage::get(&k).is_some())
    }

    pub fn save_profile(&self, name: &str) -> Result<String, String> {
        storage::set(&Config::profile_key(name)?, self.text().as_bytes())?;
        Ok(format!("Конфиг {name} сохранён"))
    }

    pub fn load_profile(&mut self, name: &str) -> Result<String, String> {
        let key = Config::profile_key(name)?;
        *self = Config::read(&key).ok_or("Такого конфига нет")?;
        Ok(format!("Конфиг {name} загружен"))
    }

    pub fn delete_profile(name: &str) -> Result<String, String> {
        storage::delete(&Config::profile_key(name)?);
        Ok(format!("Конфиг {name} удалён"))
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
            return Ok("/rv | toggle <имя> | list | config save/load/delete <имя> | theme black/white | alpha 0-100 | name <текст> | nick <ник> | cross plus/dot/square/circle/x | size 1-12 | gap 0-10 | zoom 2-10 | fov 30-110 | pos <info/status/item/block/keys> <tl/tr/bl/br/c> | wp / wp off | off | reset".into());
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
        "config" => {
            let (action, name) = value.split_once(' ').ok_or("/rv config save|load|delete <имя>")?;
            return match action {
                "save" => cfg.save_profile(name.trim()),
                "load" => cfg.load_profile(name.trim()),
                "delete" => Config::delete_profile(name.trim()),
                _ => Err("/rv config save|load|delete <имя>".into()),
            };
        }
        "theme" => match value {
            "black" => cfg.white = false,
            "white" => cfg.white = true,
            _ => return Err("/rv theme black или white".into()),
        },
        "alpha" => cfg.alpha = number(value, 0.0, 100.0)? as u32,
        "name" if !value.is_empty() => cfg.name = value.chars().take(32).collect(),
        "nick" => cfg.nick = value.chars().take(16).collect(),
        "cross" if CROSSES.contains(&value) => cfg.cross = value.into(),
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
        "off" => cfg.disable_all(),
        "reset" => *cfg = Config::default(),
        _ => return Err("Неизвестная команда: /rv help".into()),
    }
    Ok("Готово".into())
}
