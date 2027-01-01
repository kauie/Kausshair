use serde::{Deserialize, Serialize};
use std::{
    fs,
    path::{Path, PathBuf},
};

pub const COLORS: [&str; 3] = ["Purple", "Yellow", "Red"];
pub const WEAPONS: [&str; 7] = [
    "Stinger",
    "Ares (ADS)",
    "Odin (ADS)",
    "Spectre",
    "Phantom",
    "Vandal",
    "Frenzy",
];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mode {
    Universal,
    Valorant,
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Crosshair {
    pub shape: u32,
    pub size: u32,
    pub stroke: u32,
    pub gap: u32,
    pub opacity: u32,
    pub outline: bool,
    pub dot: bool,
    pub fill: u32,
    pub edge: u32,
    pub dx: i32,
    pub dy: i32,
    pub display: String,
    pub visible: bool,
    pub toggle_key: u16,
    pub theme: u32,
}
impl Default for Crosshair {
    fn default() -> Self {
        Self {
            shape: 0,
            size: 21,
            stroke: 2,
            gap: 4,
            opacity: 100,
            outline: true,
            dot: false,
            fill: 0xffffff,
            edge: 0,
            dx: 0,
            dy: 0,
            display: String::new(),
            visible: true,
            toggle_key: 0x0343,
            theme: 0,
        }
    }
}
impl Crosshair {
    pub fn validate(&self) -> Result<(), String> {
        if self.shape > 4
            || !(2..=128).contains(&self.size)
            || !(1..=32).contains(&self.stroke)
            || self.gap > 126
            || !(1..=100).contains(&self.opacity)
            || self.fill > 0xffffff
            || self.edge > 0xffffff
            || !(-8192..=8192).contains(&self.dx)
            || !(-8192..=8192).contains(&self.dy)
            || self.theme > 2
            || self.display.len() > 128
            || !valid_hotkey(self.toggle_key)
        {
            return Err("Crosshair settings are outside the supported range.".into());
        }
        Ok(())
    }
    pub fn code(&self) -> String {
        format!(
            "KAU1-{:02X}{:02X}{:02X}{:02X}{:02X}{:02X}-{:06X}{:06X}",
            self.shape,
            self.size,
            self.stroke,
            self.gap,
            self.opacity,
            self.outline as u32 | ((self.dot as u32) << 1),
            self.fill,
            self.edge
        )
    }
    pub fn with_code(&self, code: &str) -> Result<Self, String> {
        let code = code.trim();
        if !code.is_ascii()
            || code.len() != 30
            || !code.starts_with("KAU1-")
            || &code[17..18] != "-"
        {
            return Err("Paste the complete KAU1 crosshair code.".into());
        }
        let hex = |a, b| {
            u32::from_str_radix(&code[a..b], 16)
                .map_err(|_| "The crosshair code contains an invalid color or number.".to_string())
        };
        let mut v = self.clone();
        v.shape = hex(5, 7)?;
        v.size = hex(7, 9)?;
        v.stroke = hex(9, 11)?;
        v.gap = hex(11, 13)?;
        v.opacity = hex(13, 15)?;
        let flags = hex(15, 17)?;
        if flags > 3 {
            return Err("Unknown crosshair code flags.".into());
        }
        v.outline = flags & 1 != 0;
        v.dot = flags & 2 != 0;
        v.fill = hex(18, 24)?;
        v.edge = hex(24, 30)?;
        v.validate()?;
        Ok(v)
    }
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default)]
pub struct Guide {
    pub weapon: usize,
    pub toggle_key: u16,
    pub next_key: u16,
    pub prev_key: u16,
    pub crouch_key: u16,
    pub crouch_toggle: bool,
}
impl Default for Guide {
    fn default() -> Self {
        Self {
            weapon: 0,
            toggle_key: 0x0352,
            next_key: 0x0347,
            prev_key: 0x0346,
            crouch_key: 0xa0,
            crouch_toggle: false,
        }
    }
}
impl Guide {
    pub fn validate(&self) -> Result<(), String> {
        if self.weapon >= 7
            || !valid_crouch(self.crouch_key)
            || ![self.toggle_key, self.next_key, self.prev_key]
                .into_iter()
                .all(valid_hotkey)
        {
            return Err("Invalid spray guide settings.".into());
        }
        Ok(())
    }
}
pub fn valid_crouch(k: u16) -> bool {
    (0xa0..=0xa5).contains(&k)
        || (b'A' as u16..=b'Z' as u16).contains(&k)
        || (b'0' as u16..=b'9' as u16).contains(&k)
}
pub fn valid_hotkey(k: u16) -> bool {
    k == 0 || (k & 0xff > 0 && k & 0xff < 255 && k >> 8 <= 15)
}

#[derive(Clone, Debug, Serialize, Deserialize, PartialEq)]
#[serde(default, rename_all = "PascalCase")]
pub struct Filter {
    pub source: String,
    pub output: String,
    pub background: i32,
    pub outline: i32,
    pub contrast: i32,
    pub matching: i32,
    pub frame_limit: u32,
    pub display: String,
    pub game_only: bool,
    pub low_latency: bool,
    pub boost_outlines: bool,
    pub screen_proof: bool,
    pub custom_color: String,
}
impl Default for Filter {
    fn default() -> Self {
        Self {
            source: "Purple".into(),
            output: "Purple".into(),
            background: -5,
            outline: 10,
            contrast: 5,
            matching: 32,
            frame_limit: 0,
            display: String::new(),
            game_only: true,
            low_latency: true,
            boost_outlines: true,
            screen_proof: true,
            custom_color: "#DC75FF".into(),
        }
    }
}
impl Filter {
    pub fn effective_game_only(&self) -> bool {
        self.game_only || !self.screen_proof
    }
    pub fn validate(&mut self) {
        if !COLORS.contains(&self.source.as_str()) {
            self.source = "Purple".into();
        }
        if !["Purple", "Yellow", "Red", "Custom"].contains(&self.output.as_str()) {
            self.output = "Purple".into();
        }
        self.custom_color = hex_rgb(&self.custom_color)
            .map(|v| format!("#{v:06X}"))
            .unwrap_or("#DC75FF".into());
        self.background = self.background.clamp(-35, 35);
        self.outline = self.outline.clamp(-30, 50);
        self.contrast = self.contrast.clamp(-30, 50);
        self.matching = self.matching.clamp(0, 100);
        if ![0, 60, 90, 120, 144, 165, 240].contains(&self.frame_limit) {
            self.frame_limit = 0;
        }
    }
    pub fn recommended(&mut self) {
        self.background = -5;
        self.outline = 10;
        self.contrast = 5;
        self.matching = if self.source == "Purple" { 32 } else { 22 };
    }
    pub fn output_rgb(&self) -> [f32; 3] {
        let rgb = match self.output.as_str() {
            "Yellow" => 0xffe64f,
            "Red" => 0xff526d,
            "Custom" => hex_rgb(&self.custom_color).unwrap_or(0xdc75ff),
            _ => 0xdc75ff,
        };
        rgb_floats(rgb)
    }
}
pub fn hex_rgb(s: &str) -> Option<u32> {
    let s = s.trim().strip_prefix('#').unwrap_or(s.trim());
    if s.len() != 6 || !s.is_ascii() {
        None
    } else {
        u32::from_str_radix(s, 16).ok()
    }
}
pub fn rgb_floats(rgb: u32) -> [f32; 3] {
    [
        ((rgb >> 16) & 255) as f32 / 255.,
        ((rgb >> 8) & 255) as f32 / 255.,
        (rgb & 255) as f32 / 255.,
    ]
}
pub fn colorref_to_rgb(c: u32) -> u32 {
    ((c & 255) << 16) | (c & 0xff00) | ((c >> 16) & 255)
}

#[derive(Clone, Debug, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub crosshair: Crosshair,
    pub filter: Filter,
    pub guide: Guide,
    pub version: u32,
    pub imported: Vec<String>,
}
impl Settings {
    pub fn validate(&mut self) -> Result<(), String> {
        self.crosshair.validate()?;
        self.guide.validate()?;
        self.filter.validate();
        if self.version > 1 {
            return Err("These settings need a newer Kausshair version.".into());
        }
        self.version = 1;
        Ok(())
    }
    pub fn import_bin(&mut self, data: &[u8]) -> Result<(), String> {
        if ![116, 124, 132, 140, 148, 152].contains(&data.len()) {
            return Err("Unsupported Kausshair settings.bin size.".into());
        }
        let mut ints = [0i32; 38];
        let d = Self::legacy_defaults();
        for (i, x) in ints.iter_mut().enumerate() {
            *x = d[i];
        }
        for (i, x) in data.as_chunks::<4>().0.iter().enumerate() {
            ints[i] = i32::from_le_bytes(*x);
        }
        if ints[0] != 1
            || ints[29] < 0
            || ints[29] > 1
            || ints[30] < 0
            || ints[30] > 2
            || !(10..=400).contains(&ints[32])
            || !(0..=1).contains(&ints[34])
            || !(0..=1).contains(&ints[6])
            || !(0..=1).contains(&ints[9])
            || data[114..116] != [0, 0]
        {
            return Err("Invalid legacy settings.".into());
        }
        let display: Vec<u16> = data[52..116]
            .as_chunks::<2>()
            .0
            .iter()
            .map(|v| u16::from_le_bytes([v[0], v[1]]))
            .take_while(|v| *v != 0)
            .collect();
        let c = Crosshair {
            shape: ints[1] as u32,
            size: ints[2] as u32,
            stroke: ints[3] as u32,
            gap: ints[4] as u32,
            opacity: ints[5] as u32,
            outline: ints[6] != 0,
            dx: ints[7],
            dy: ints[8],
            visible: ints[9] != 0,
            toggle_key: u16::try_from(ints[10]).map_err(|_| "Invalid legacy shortcut.")?,
            fill: ints[11] as u32,
            edge: ints[12] as u32,
            display: String::from_utf16(&display).map_err(|_| "Invalid display name.")?,
            dot: ints[29] != 0,
            theme: ints[30] as u32,
        };
        let guide = Guide {
            toggle_key: u16::try_from(ints[31]).map_err(|_| "Invalid guide shortcut.")?,
            crouch_key: u16::try_from(ints[33]).map_err(|_| "Invalid crouch key.")?,
            crouch_toggle: ints[34] != 0,
            weapon: ints[35] as usize,
            next_key: u16::try_from(ints[36]).map_err(|_| "Invalid weapon shortcut.")?,
            prev_key: u16::try_from(ints[37]).map_err(|_| "Invalid weapon shortcut.")?,
        };
        c.validate()?;
        guide.validate()?;
        self.crosshair = c;
        self.guide = guide;
        Ok(())
    }
    fn legacy_defaults() -> [i32; 38] {
        let mut a = [0; 38];
        a[..13].copy_from_slice(&[1, 0, 21, 2, 4, 100, 1, 0, 0, 1, 0x0343, 0xffffff, 0]);
        a[31] = 0x0352;
        a[32] = 100;
        a[33] = 0xa0;
        a[36] = 0x0347;
        a[37] = 0x0346;
        a
    }
    pub fn import_file(&mut self, path: &Path) -> Result<(), String> {
        if fs::metadata(path).map_err(|e| e.to_string())?.len() > 1_048_576 {
            return Err("Settings file is too large.".into());
        }
        let bytes = fs::read(path).map_err(|e| e.to_string())?;
        if path
            .extension()
            .is_some_and(|s| s.eq_ignore_ascii_case("bin"))
        {
            self.import_bin(&bytes)?;
        } else {
            let value: serde_json::Value =
                serde_json::from_slice(&bytes).map_err(|e| e.to_string())?;
            if value.get("crosshair").is_some() {
                let mut candidate: Self =
                    serde_json::from_value(value).map_err(|e| e.to_string())?;
                candidate.validate()?;
                *self = candidate;
            } else if value.get("Source").is_some() {
                let mut f: Filter = serde_json::from_value(value).map_err(|e| e.to_string())?;
                f.validate();
                self.filter = f;
            } else {
                return Err("This is not a Kausshair or Outline Lab settings file.".into());
            }
        }
        self.imported.push(path.to_string_lossy().into_owned());
        Ok(())
    }
}
pub fn settings_path() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(std::env::temp_dir)
        .join("Kausshair")
        .join("settings-rust.json")
}
pub fn load(path: &Path) -> Result<(Settings, String), String> {
    if path.exists() {
        if fs::metadata(path).map_err(|e| e.to_string())?.len() > 1_048_576 {
            return Err("Saved settings file is too large. The file was kept.".into());
        }
        let mut s: Settings = serde_json::from_slice(&fs::read(path).map_err(|e| e.to_string())?)
            .map_err(|e| {
            format!("Saved settings could not be read: {e}. The file was kept.")
        })?;
        s.validate()?;
        return Ok((s, "Ready".into()));
    }
    let mut s = Settings {
        version: 1,
        ..Default::default()
    };
    let mut notes = Vec::new();
    if let Some(local) = std::env::var_os("LOCALAPPDATA") {
        let local = PathBuf::from(local);
        for p in [
            local.join("Kausshair/settings.bin"),
            local.join("Centerline/settings.bin"),
        ] {
            if p.exists() {
                match s.import_file(&p) {
                    Ok(()) => notes.push("Crosshair settings imported".to_string()),
                    Err(e) => notes.push(e),
                }
                break;
            }
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let dir = exe.parent().unwrap();
        let candidates = [
            dir.join("legacy-filter.json"),
            dir.join("settings.json"),
            dir.parent()
                .unwrap_or(dir)
                .join("Outline Lab Live 0.4/settings.json"),
        ];
        for p in candidates {
            if p.exists() {
                match s.import_file(&p) {
                    Ok(()) => notes.push("Filter settings imported".into()),
                    Err(e) => notes.push(e),
                }
                break;
            }
        }
    }
    s.validate()?;
    Ok((
        s,
        if notes.is_empty() {
            "Ready".into()
        } else {
            notes.join(" · ")
        },
    ))
}
pub fn save(path: &Path, s: &Settings) -> Result<(), String> {
    use windows::{
        Win32::Storage::FileSystem::{
            MOVEFILE_REPLACE_EXISTING, MOVEFILE_WRITE_THROUGH, MoveFileExW,
        },
        core::PCWSTR,
    };
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let temp = path.with_extension("json.tmp");
    let bytes = serde_json::to_vec_pretty(s).map_err(|e| e.to_string())?;
    let mut f = fs::File::create(&temp).map_err(|e| e.to_string())?;
    use std::io::Write;
    f.write_all(&bytes)
        .and_then(|_| f.sync_all())
        .map_err(|e| e.to_string())?;
    drop(f);
    let from: Vec<u16> = temp
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    let to: Vec<u16> = path
        .as_os_str()
        .to_string_lossy()
        .encode_utf16()
        .chain(Some(0))
        .collect();
    unsafe {
        MoveFileExW(
            PCWSTR(from.as_ptr()),
            PCWSTR(to.as_ptr()),
            MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH,
        )
        .map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn codes() {
        let c = Crosshair::default();
        for shape in 0..5 {
            let mut s = c.clone();
            s.shape = shape;
            s.dot = true;
            s.fill = 0x321524;
            let v = s.with_code(&s.code()).unwrap();
            assert_eq!(v, s);
        }
        let v = c.with_code("KAU1-001002066401-FFFFFF321524").unwrap();
        assert_eq!((v.size, v.stroke, v.gap), (16, 2, 6));
        assert!(c.with_code("KAU1-001002066404-FFFFFF321524").is_err());
        assert!(c.with_code("KAU1-Invalid").is_err());
        assert_eq!(colorref_to_rgb(0x321524), 0x241532);
    }
    #[test]
    fn legacy_versions() {
        let ints = Settings::legacy_defaults();
        let mut bytes: Vec<u8> = ints.iter().flat_map(|v| v.to_le_bytes()).collect();
        bytes[4..8].copy_from_slice(&1i32.to_le_bytes());
        bytes[8..12].copy_from_slice(&15i32.to_le_bytes());
        for n in [116, 124, 132, 140, 148, 152] {
            let mut s = Settings::default();
            s.import_bin(&bytes[..n]).unwrap();
            assert_eq!((s.crosshair.shape, s.crosshair.size), (1, 15));
            assert_eq!(s.guide.prev_key, 0x0346);
        }
        bytes[144..148].copy_from_slice(&0x0821i32.to_le_bytes());
        bytes[148..152].copy_from_slice(&0x0822i32.to_le_bytes());
        let mut extended = Settings::default();
        extended.import_bin(&bytes).unwrap();
        assert_eq!(
            (extended.guide.next_key, extended.guide.prev_key),
            (0x0821, 0x0822)
        );
        bytes[128..132].copy_from_slice(&401i32.to_le_bytes());
        assert!(Settings::default().import_bin(&bytes).is_err());
    }
    #[test]
    fn filter_import() {
        let mut s = Settings::default();
        let j = r##"{"Source":"Red","Output":"Custom","FrameLimit":120,"GameOnly":false,"ScreenProof":false,"CustomColor":"#00ff99"}"##;
        s.filter = serde_json::from_str(j).unwrap();
        s.filter.validate();
        assert_eq!(s.filter.frame_limit, 120);
        assert!(!s.filter.game_only);
        assert!(s.filter.effective_game_only());
        assert_eq!(s.filter.custom_color, "#00FF99");
        assert!(hex_rgb("#zzzzzz").is_none());
    }
    #[test]
    fn import_and_atomic_save_keep_legacy_files() {
        use std::os::windows::fs::OpenOptionsExt;
        let root = std::env::current_dir().unwrap().join("target/test-data");
        fs::create_dir_all(&root).unwrap();
        let dir = root.join(format!(
            "{}-{}",
            std::process::id(),
            crate::native::now_100ns()
        ));
        fs::create_dir(&dir).unwrap();
        let legacy = dir.join("settings.bin");
        let raw: Vec<u8> = Settings::legacy_defaults()
            .iter()
            .flat_map(|v| v.to_le_bytes())
            .collect();
        fs::write(&legacy, &raw).unwrap();
        let filter = dir.join("filter.json");
        let original = r##"{"Source":"Yellow","Output":"Custom","CustomColor":"#12ABEF","FrameLimit":120,"ScreenProof":false,"GameOnly":false}"##;
        fs::write(&filter, original).unwrap();
        let mut s = Settings {
            version: 1,
            ..Default::default()
        };
        s.import_file(&legacy).unwrap();
        s.import_file(&filter).unwrap();
        let new = dir.join("settings-rust.json");
        save(&new, &s).unwrap();
        s.crosshair.size = 77;
        save(&new, &s).unwrap();
        assert_eq!(load(&new).unwrap().0.crosshair.size, 77);
        let before = fs::read(&new).unwrap();
        let locked = fs::OpenOptions::new()
            .read(true)
            .share_mode(0)
            .open(&new)
            .unwrap();
        s.crosshair.size = 78;
        assert!(save(&new, &s).is_err());
        drop(locked);
        assert_eq!(fs::read(&new).unwrap(), before);
        assert_eq!(fs::read(&legacy).unwrap(), raw);
        assert_eq!(fs::read_to_string(&filter).unwrap(), original);
        let restored = load(&new).unwrap().0;
        assert_eq!(restored.filter.frame_limit, 120);
        assert!(!restored.filter.screen_proof);
        assert_eq!(restored.filter.custom_color, "#12ABEF");
        let temporary = new.with_extension("json.tmp");
        for p in [&legacy, &filter, &new, &temporary] {
            if p.exists() {
                fs::remove_file(p).unwrap();
            }
        }
        fs::remove_dir(dir).unwrap();
    }
}
