//! Настройки, конфиги и команды /rv.
use crate::options::{OPTIONS, THEMES};
use horizon_mod_sdk::storage;

macro_rules! modules {
    ($($group:literal: { $($v:ident $id:literal $title:literal $about:literal,)* })*) => {
        #[derive(Clone, Copy, PartialEq, Debug)]
        pub enum Module { $($($v,)*)* }

        impl Module {
            pub const ALL: &'static [Module] = &[$($(Module::$v,)*)*];
            /// Окна меню.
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
    "COMBAT": {
        Crosshair "crosshair" "Crosshair" "Свой прицел",
        HitMarker "hit" "Hit Marker" "Метка клика",
        HitBubble "bubble" "Hit Bubble" "Кольцо при ударе",
        Particles "particles" "Particles" "Искры при ударе",
        Crit "crit" "Crit Effect" "Удар в падении",
        Cooldown "cooldown" "Cooldown" "Перезарядка удара",
        Shake "shake" "Hit Shake" "Тряска камеры",
        SwordSlash "slash" "Sword Slash" "Дуга взмаха",
        ClickRipple "ripple" "Use Ripple" "Волна при использовании",
        Zoom "zoom" "Zoom (C)" "Приближение",
        Scope "scope" "Scope" "Прицел зума",
    }
    "PLAYER": {
        JumpCircle "jump" "Jump Circle" "Кольцо при прыжке",
        LandCircle "land" "Land Circle" "Волна при приземлении",
        Trail "trail" "Trail" "Лента за спиной",
        Footprints "steps" "Footprints" "Следы на земле",
        Orbit "orbit" "Orbit Aura" "Огни вокруг тебя",
        ChinaHat "hat" "China Hat" "Шляпа (видно в F5)",
        Halo "halo" "Halo" "Нимб (видно в F5)",
        Wings "wings" "Wings" "Крылья (видно в F5)",
        AuraRings "rings" "Aura Rings" "Кольца вокруг тела",
        Spiral "spiral" "Spiral" "Спираль вокруг тебя",
        Afterimage "ghost" "Afterimage" "Силуэты позади на бегу",
        Hitbox "hitbox" "My Hitbox" "Свой хитбокс (F5)",
        LookArrow "arrow" "Look Arrow" "Стрелка взгляда на земле",
        RuneCircle "rune" "Rune Circle" "Магический круг под ногами",
        Comets "comets" "Comets" "Две кометы вокруг тебя",
        Hearts "hearts" "Hearts" "Сердечки вверх",
        Confetti "confetti" "Confetti" "Салют после падения",
        Crown "crown" "Crown" "Корона (F5)",
        Horns "horns" "Horns" "Рожки (F5)",
        Tail "tail" "Tail" "Хвост (F5)",
        Cape "cape" "Cape" "Плащ, развевается (F5)",
        BackSwords "swords" "Back Swords" "Мечи за спиной (F5)",
        StarCrown "starcrown" "Star Crown" "Звёзды вокруг головы (F5)",
        Saturn "saturn" "Saturn Ring" "Кольцо Сатурна",
        Shield "shield" "Shield" "Сфера-щит",
        Pillar "pillar" "Light Pillar" "Столбы света вокруг",
        Tornado "tornado" "Tornado" "Вихрь вокруг тебя",
        Pentagram "pentagram" "Pentagram" "Звезда под ногами",
        Sonar "sonar" "Sonar" "Волны от ног",
        Shadow "shadow" "Soft Shadow" "Тень под ногами",
        Sparks "sparks" "Run Sparks" "Искры на бегу",
    }
    "WORLD": {
        BlockOverlay "overlay" "BlockOverlay" "Подсветка блока",
        ChunkBorder "border" "Chunk Lines" "Границы чанка",
        Trajectory "trajectory" "Trajectory" "Дуга броска",
        PlaceEffect "place" "Place FX" "Вспышка поставленного блока",
        BreakEffect "break" "Break FX" "Осколки сломанного блока",
        WorldParticles "world" "Snow" "Снежинки",
        Fireflies "flies" "Fireflies" "Светлячки",
        Stars "stars" "Stars" "Мерцающие звёзды",
        TimeChanger "timechange" "TimeChanger" "Смена времени",
        NightVision "night" "NightVision" "Нужны читы",
        FarTerrain "far" "Far Terrain" "Дальний ландшафт",
        Breadcrumbs "crumbs" "Breadcrumbs" "Твой путь, чтобы не заблудиться",
        Rain "rain" "Rain" "Свой дождь",
        Sakura "sakura" "Sakura" "Лепестки",
        Bubbles "bubbles" "Bubbles" "Пузыри вверх",
        AimPoint "aim" "Aim Point" "Точка, куда смотришь",
        ReachCircle "reachring" "Reach Circle" "Круг дистанции удара",
        Strike "strike" "Strike" "Молния там, куда бьёшь",
        Butterflies "butterflies" "Butterflies" "Бабочки",
        Grid "grid" "Ground Grid" "Сетка на уровне ног",
        Lanterns "lanterns" "Lanterns" "Летающие фонарики",
        Embers "embers" "Embers" "Угольки вверх",
        Leaves "leaves" "Leaves" "Листопад",
        CompassRing "compassring" "Compass Ring" "Стороны света вокруг",
    }
    "SCREEN": {
        Damage "damage" "Damage FX" "Вспышка урона",
        LowHealth "lowhp" "Low HP" "Рамка при низком HP",
        Heartbeat "heart" "Heartbeat" "Пульс при низком HP",
        Vignette "vignette" "Vignette" "Тёмные края",
        Dim "dim" "Screen Dim" "Затемнение",
        Glow "glow" "Pulse Glow" "Пульсирующая рамка",
        Cinema "cinema" "Cinema Bars" "Киношные полосы",
        SpeedLines "lines" "Speed Lines" "Линии скорости",
        Hotbar "hotbar" "Hotbar Line" "Полоска над хотбаром",
        Aurora "aurora" "Aurora" "Сияние сверху экрана",
        Matrix "matrix" "Matrix" "Цифровой дождь по краям",
        RainbowBorder "border_rgb" "RGB Border" "Радужная рамка",
        SpeedRing "speedring" "Speed Ring" "Кольцо скорости у прицела",
        Meteors "meteors" "Meteors" "Метеоры вверху экрана",
        Fireworks "fireworks" "Fireworks" "Салюты вверху экрана",
        Scanlines "scanlines" "Scanlines" "Линии старого монитора",
        Frost "frost" "Frost" "Иней по краям",
        Grain "grain" "Film Grain" "Киношное зерно",
        ScreenDrops "drops" "Screen Drops" "Капли на экране",
        Corners "corners" "Corners" "Уголки экрана",
        Warp "warp" "Warp Stars" "Звёздный варп по краям",
        Waves "waves" "Waves" "Волны снизу",
        Equalizer "equalizer" "Equalizer" "Эквалайзер над хотбаром",
    }
    "HUD": {
        Watermark "watermark" "Watermark" "Название в углу",
        Island "island" "Island" "Плашка сверху: имя, FPS, время",
        ModuleList "list" "Module List" "Список включённых",
        Status "status" "Status HUD" "Здоровье и голод",
        Item "item" "Item HUD" "Предмет в руке",
        Block "block" "Block HUD" "Блок и дистанция",
        Keystrokes "keys" "Keystrokes" "Клавиши и CPS",
        Compass "compass" "Compass" "Компас сверху",
        Minimap "minimap" "Minimap" "Миникарта",
        SpeedGraph "speedgraph" "Speed Graph" "График скорости",
        FpsGraph "fpsgraph" "FPS Graph" "График FPS",
        HpText "hptext" "HP Center" "HP под прицелом",
        ItemCount "count" "Item Count" "Количество над хотбаром",
        Radar "radar" "WP Radar" "Радар меток",
        CpsGraph "cpsgraph" "CPS Graph" "График кликов",
        SlotPopup "slot" "Slot Popup" "Название выбранного предмета",
    }
    "INFO": {
        Fps "fps" "FPS" "Кадры в секунду",
        Coords "coords" "Coords" "Координаты",
        Direction "direction" "Direction" "Сторона света",
        Angles "angles" "Yaw/Pitch" "Углы взгляда",
        Speed "speed" "Speed" "Скорость",
        Time "time" "World Time" "Время мира",
        Day "day" "Day" "Номер дня",
        Chunk "chunk" "Chunk" "Координаты чанка",
        Nether "nether" "Nether XZ" "Пересчёт Ада",
        Stats "stats" "Stats" "Прыжки, смерти, путь",
        Combo "combo" "Crit Combo" "Серия критов",
        SessionTimer "session" "Session" "Время в игре",
        Cps "cps" "CPS" "Клики в секунду",
        MoveState "state" "Move State" "Бег, присед, полёт",
        FallDistance "fall" "Fall Height" "Высота падения",
        Stopwatch "stopwatch" "Stopwatch" "Секундомер: выкл сбрасывает",
        Reach "reach" "Distance" "Дистанция до блока",
        NightTimer "nighttimer" "Night Timer" "Сколько до ночи или утра",
        MaxSpeed "maxspeed" "Max Speed" "Рекорд скорости",
        Trip "trip" "Trip Meter" "Путь с момента включения",
        OreHelper "ores" "Ore Level" "Какая руда на этой высоте",
    }
    "UTILITY": {
        Waypoint "waypoint" "Waypoints" "Метки на блоках (B)",
        WaypointList "wplist" "WP List" "Список меток",
        WaypointArrow "wparrow" "WP Arrow" "Стрелка к ближней метке",
        Tracers "tracers" "Tracers" "Линии к меткам",
        DeathPoint "death" "Death Point" "Где умер",
        FoodWarn "foodwarn" "Low Food" "Мало еды",
        Notify "notify" "Notify" "Уведомления",
        ChatAlert "chatalert" "Chat Alert" "Твой ник в чате",
        Streamer "streamer" "Streamer" "Прячет координаты",
        Optimizer "optimizer" "Optimizer" "Меньше нагрузки, больше FPS",
        BreakReminder "rest" "Rest Reminder" "Напоминает отдохнуть",
        VoidWarn "void" "Void Warn" "Близко бездна",
        BridgeHelper "bridge" "Bridge Help" "Угол и блоки для моста",
    }
}

impl Module {
    pub fn parse(s: &str) -> Option<Module> {
        Module::ALL.iter().copied().find(|m| m.id() == s)
    }
}

/// HUD-блоки, которые можно перетаскивать в HUD Editor.
pub const ELEMENTS: [&str; 9] = [
    "info", "status", "item", "block", "keys", "list", "speedgraph", "fpsgraph", "wplist",
];
/// Клавиш для биндов функций.
pub const BINDS: u8 = 8;

#[derive(Clone, Debug)]
pub struct Config {
    on: [bool; Module::ALL.len()],
    pub name: String,
    pub nick: String,
    /// Значения OPTIONS по порядку.
    pub opts: [u8; OPTIONS.len()],
    /// Бинд функции: 0 — нет, 1..=BINDS.
    pub binds: [u8; Module::ALL.len()],
    /// Своё место HUD-блока в долях экрана.
    pub hud: [Option<(f32, f32)>; ELEMENTS.len()],
    /// Насколько функция проявилась, 0..1. Только для отрисовки.
    pub levels: Vec<f32>,
}

impl Default for Config {
    /// Все функции выключены.
    fn default() -> Self {
        Config {
            on: [false; Module::ALL.len()],
            name: "RootVisuals".into(),
            nick: String::new(),
            opts: std::array::from_fn(|i| OPTIONS[i].default),
            binds: [0; Module::ALL.len()],
            hud: [None; ELEMENTS.len()],
            levels: Vec::new(),
        }
    }
}

const CURRENT: &str = "current";
const PROFILES: &str = "profiles";
pub const MAX_PROFILES: usize = 10;

/// Готовые наборы.
pub const PRESETS: [(&str, &[Module]); 4] = [
    ("PvP", &[
        Module::Crosshair, Module::HitMarker, Module::Particles, Module::Crit, Module::Cooldown,
        Module::Keystrokes, Module::Status, Module::Item, Module::Fps, Module::Combo,
        Module::LowHealth, Module::Zoom,
    ]),
    ("Beautiful", &[
        Module::Trail, Module::JumpCircle, Module::LandCircle, Module::Orbit, Module::Fireflies,
        Module::Glow, Module::Vignette, Module::Island, Module::BlockOverlay, Module::Particles,
        Module::SwordSlash, Module::Trajectory,
    ]),
    ("Clean HUD", &[
        Module::Watermark, Module::Fps, Module::Coords, Module::Direction, Module::Time,
        Module::Compass, Module::Status, Module::Zoom,
    ]),
    ("All off", &[]),
];

impl Config {
    pub fn level(&self, m: Module) -> f32 {
        self.levels.get(m as usize).copied().unwrap_or(1.0)
    }
    /// Копия для отрисовки: выключенное ещё видно, пока тает; `hidden`
    /// убирает функции (оптимизатор).
    pub fn reveal(&mut self, hidden: &[Module]) {
        for m in Module::ALL {
            if self.level(*m) > 0.0 {
                self.on[*m as usize] = true;
            }
        }
        for m in hidden {
            self.on[*m as usize] = false;
        }
    }
    pub fn is_on(&self, m: Module) -> bool {
        self.on[m as usize]
    }
    pub fn toggle(&mut self, m: Module) {
        self.on[m as usize] ^= true;
    }
    pub fn disable_all(&mut self) {
        self.on = [false; Module::ALL.len()];
    }
    /// Включает ровно функции набора, настройки не трогает.
    pub fn preset(&mut self, i: usize) {
        self.disable_all();
        for m in PRESETS[i].1 {
            self.on[*m as usize] = true;
        }
    }

    pub fn find(module: Option<Module>, key: &str) -> Option<usize> {
        OPTIONS.iter().position(|o| o.module == module && o.key == key)
    }
    /// Номер выбранного значения настройки функции.
    pub fn opt(&self, module: Module, key: &str) -> usize {
        Config::find(Some(module), key).map_or(0, |i| usize::from(self.opts[i]))
    }
    pub fn global(&self, key: &str) -> usize {
        Config::find(None, key).map_or(0, |i| usize::from(self.opts[i]))
    }
    pub fn set_global(&mut self, key: &str, value: usize) {
        if let Some(i) = Config::find(None, key) {
            self.set(i, value);
        }
    }
    pub fn set(&mut self, i: usize, value: usize) {
        self.opts[i] = value.min(OPTIONS[i].values.len() - 1) as u8;
    }
    pub fn step(&mut self, i: usize, back: bool) {
        let n = OPTIONS[i].values.len();
        let shift = if back { n - 1 } else { 1 };
        self.opts[i] = ((usize::from(self.opts[i]) + shift) % n) as u8;
    }
    pub fn theme(&self) -> (&'static str, u32, u32, u32) {
        THEMES[self.global("theme").min(THEMES.len() - 1)]
    }
    pub fn fov(&self) -> f32 {
        30.0 + self.global("fov") as f32 * 10.0
    }
    pub fn zoom(&self) -> f32 {
        [2.0, 3.0, 4.0, 6.0, 8.0][self.opt(Module::Zoom, "factor")]
    }

    /// Всё по именам, чтобы конфиги переживали обновления.
    pub fn text(&self) -> String {
        let mut text = format!("name={}\nnick={}\n", self.name, self.nick);
        for (o, value) in OPTIONS.iter().zip(self.opts) {
            let owner = o.module.map_or("global", Module::id);
            text += &format!("opt={owner}.{} {value}\n", o.key);
        }
        for (id, place) in ELEMENTS.iter().zip(self.hud) {
            if let Some((x, y)) = place {
                text += &format!("hud={id} {x} {y}\n");
            }
        }
        for m in Module::ALL {
            if self.binds[*m as usize] != 0 {
                text += &format!("bind={} {}\n", m.id(), self.binds[*m as usize]);
            }
            if self.is_on(*m) {
                text += &format!("on={}\n", m.id());
            }
        }
        text
    }

    fn line(&mut self, key: &str, value: &str) -> Option<()> {
        match key {
            "on" => {
                let m = Module::parse(value)?;
                self.on[m as usize] = true;
            }
            "name" => self.name = value.into(),
            "nick" => self.nick = value.into(),
            "opt" => {
                let (name, value) = value.split_once(' ')?;
                let (owner, key) = name.split_once('.')?;
                let module = match owner {
                    "global" => None,
                    id => Some(Module::parse(id)?),
                };
                let i = Config::find(module, key)?;
                self.set(i, value.parse().ok()?);
            }
            "bind" => {
                let (id, n) = value.split_once(' ')?;
                self.binds[Module::parse(id)? as usize] = n.parse().ok().filter(|n| *n <= BINDS)?;
            }
            "hud" => {
                let mut parts = value.split(' ');
                let id = parts.next()?;
                let i = ELEMENTS.iter().position(|e| *e == id)?;
                let x: f32 = parts.next()?.parse().ok()?;
                let y: f32 = parts.next()?.parse().ok()?;
                self.hud[i] = Some((x.clamp(0.0, 1.0), y.clamp(0.0, 1.0)));
            }
            _ => {}
        }
        Some(())
    }

    fn parse(text: &str) -> Config {
        let mut cfg = Config::default();
        for line in text.lines() {
            if let Some((key, value)) = line.split_once('=') {
                let _ = cfg.line(key, value);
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
        if name.is_empty() || name.len() > 24 || !name.chars().all(good) {
            return Err("Имя конфига: a-z, 0-9, _ или -".into());
        }
        Ok(format!("cfg.{name}"))
    }

    /// Имена сохранённых конфигов.
    pub fn profiles() -> Vec<String> {
        let mut names: Vec<String> = storage::get(PROFILES)
            .and_then(|b| String::from_utf8(b).ok())
            .map(|t| t.lines().map(str::to_string).collect())
            .unwrap_or_default();
        // Слоты из старых версий.
        for n in 1..=3 {
            let name = format!("slot{n}");
            if !names.contains(&name) && storage::get(&format!("cfg.{name}")).is_some() {
                names.push(name);
            }
        }
        names
    }

    fn write_profiles(names: &[String]) {
        let _ = storage::set(PROFILES, names.join("\n").as_bytes());
    }

    pub fn save_profile(&self, name: &str) -> Result<String, String> {
        let key = Config::profile_key(name)?;
        let mut names = Config::profiles();
        if !names.iter().any(|n| n == name) {
            if names.len() >= MAX_PROFILES {
                return Err(format!("Максимум {MAX_PROFILES} конфигов"));
            }
            names.push(name.to_string());
        }
        storage::set(&key, self.text().as_bytes())?;
        Config::write_profiles(&names);
        Ok(format!("Конфиг {name} сохранён"))
    }

    /// Новый конфиг с первым свободным именем.
    pub fn new_profile(&self) -> Result<String, String> {
        let names = Config::profiles();
        let name = (1..)
            .map(|n| format!("config-{n}"))
            .find(|n| !names.contains(n))
            .unwrap_or_default();
        self.save_profile(&name)
    }

    pub fn load_profile(&mut self, name: &str) -> Result<String, String> {
        let key = Config::profile_key(name)?;
        *self = Config::read(&key).ok_or("Такого конфига нет")?;
        Ok(format!("Конфиг {name} загружен"))
    }

    pub fn delete_profile(name: &str) -> Result<String, String> {
        storage::delete(&Config::profile_key(name)?);
        let mut names = Config::profiles();
        names.retain(|n| n != name);
        Config::write_profiles(&names);
        Ok(format!("Конфиг {name} удалён"))
    }
}

/// Разбор `/rv <команда> <значение>`.
pub fn command(cfg: &mut Config, args: &str) -> Result<String, String> {
    let args = args.trim();
    let (cmd, value) = args.split_once(' ').unwrap_or((args, ""));
    let value = value.trim();
    match cmd {
        "help" => {
            return Ok("/rv | toggle <имя> | list | config save/load/delete <имя> | theme <имя> | name <текст> | nick <ник> | wp / wp del / wp off | off | reset".into());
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
        "theme" => {
            let i = THEMES
                .iter()
                .position(|t| t.0.eq_ignore_ascii_case(value))
                .ok_or("Нет такой темы")?;
            cfg.set_global("theme", i);
        }
        "name" if !value.is_empty() => cfg.name = value.chars().take(32).collect(),
        "nick" => cfg.nick = value.chars().take(16).collect(),
        "off" => cfg.disable_all(),
        "reset" => *cfg = Config::default(),
        _ => return Err("Неизвестная команда: /rv help".into()),
    }
    Ok("Готово".into())
}
