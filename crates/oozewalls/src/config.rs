// SECCION: CONFIG LOAD SAVE DIRS
// IPC: current wallpapers scaling mute volume hwdec slide_zoom slide_direction slide_ms slide_easing slide_reverse slide_workspaces
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Config {
    #[serde(default)]
    pub current: Option<String>,
    #[serde(default)]
    pub wallpapers: HashMap<String, String>,
    #[serde(default)]
    pub favorites: Vec<String>,
    #[serde(default)]
    pub scaling: HashMap<String, String>,
    #[serde(default)]
    pub dirs: Vec<String>,
    #[serde(default = "def_output")]
    pub output: String,
    #[serde(default = "def_true")]
    pub mute: bool,
    #[serde(default = "def_volume")]
    pub volume: u8,
    #[serde(default = "def_hwdec")]
    pub hwdec: String,
    #[serde(default = "def_ram_budget")]
    pub ram_budget_mb: u64,
    #[serde(default = "def_layer")]
    pub layer: String,
    #[serde(default = "def_static_backend")]
    pub static_backend: String,
    #[serde(default = "def_scheme")]
    pub scheme: String,
    #[serde(default)]
    pub source_index: u8,
    #[serde(default = "def_pmode")]
    pub palette_mode: String,
    #[serde(default = "def_true")]
    pub palette_auto: bool,
    #[serde(default)]
    pub colors_file: String,
    #[serde(default = "def_transition")]
    pub transition: String,
    #[serde(default = "def_transition_ms")]
    pub transition_ms: u32,
    #[serde(default = "def_language")]
    pub language: String,
    #[serde(default = "def_ui_palette")]
    pub ui_palette: String,
    #[serde(default = "def_ui_font")]
    pub ui_font: String,
    #[serde(default = "def_slide_zoom")]
    pub slide_zoom: u32,
    #[serde(default = "def_slide_direction")]
    pub slide_direction: String,
    #[serde(default = "def_slide_ms")]
    pub slide_ms: u32,
    #[serde(default = "def_slide_easing")]
    pub slide_easing: String,
    #[serde(default)]
    pub slide_reverse: bool,
    #[serde(default = "def_slide_workspaces")]
    pub slide_workspaces: u32,
    #[serde(default = "def_true")]
    pub sidebar_wide: bool,
}

pub const STATIC_BACKENDS: &[&str] = &["auto", "awww", "builtin", "mpvpaper"];
pub const SCALINGS: &[&str] = &["fit", "fill", "stretch", crate::slide::MODE];
pub const RAM_BUDGET_DEFAULT_MB: u64 = 500;
pub const RAM_BUDGET_MIN_MB: u64 = 128;
pub const RAM_BUDGET_MAX_MB: u64 = 16384;

pub fn clamp_ram_budget(mb: u64) -> u64 {
    mb.clamp(RAM_BUDGET_MIN_MB, RAM_BUDGET_MAX_MB)
}

fn def_ram_budget() -> u64 {
    RAM_BUDGET_DEFAULT_MB
}

fn def_static_backend() -> String {
    String::from("auto")
}

fn def_transition() -> String {
    String::from(crate::transition::DEFAULT_KIND)
}

fn def_transition_ms() -> u32 {
    crate::transition::DEFAULT_MS
}

fn def_scheme() -> String {
    String::from("vibrant")
}

fn def_pmode() -> String {
    String::from("dark")
}

fn def_output() -> String {
    String::from("*")
}

fn def_true() -> bool {
    true
}

fn def_volume() -> u8 {
    100
}

fn def_hwdec() -> String {
    String::from("auto-safe")
}

fn def_layer() -> String {
    String::from("background")
}

fn def_language() -> String {
    String::from("es")
}

fn def_ui_palette() -> String {
    String::from("materialooze")
}

fn def_ui_font() -> String {
    String::from("normal")
}

fn def_slide_zoom() -> u32 {
    crate::slide::ZOOM_DEFAULT
}

fn def_slide_direction() -> String {
    String::from(crate::slide::DIRECTION_DEFAULT)
}

fn def_slide_ms() -> u32 {
    crate::slide::MS_DEFAULT
}

fn def_slide_easing() -> String {
    String::from(crate::slide::EASING_DEFAULT)
}

fn def_slide_workspaces() -> u32 {
    crate::slide::WORKSPACES_DEFAULT
}

impl Default for Config {
    fn default() -> Self {
        Self {
            current: None,
            wallpapers: HashMap::new(),
            favorites: Vec::new(),
            scaling: HashMap::new(),
            dirs: default_dirs(),
            output: def_output(),
            mute: true,
            volume: 100,
            hwdec: def_hwdec(),
            ram_budget_mb: def_ram_budget(),
            layer: def_layer(),
            static_backend: def_static_backend(),
            scheme: def_scheme(),
            source_index: 0,
            palette_mode: def_pmode(),
            palette_auto: true,
            colors_file: String::new(),
            transition: def_transition(),
            transition_ms: def_transition_ms(),
            language: def_language(),
            ui_palette: def_ui_palette(),
            ui_font: def_ui_font(),
            slide_zoom: def_slide_zoom(),
            slide_direction: def_slide_direction(),
            slide_ms: def_slide_ms(),
            slide_easing: def_slide_easing(),
            slide_reverse: false,
            slide_workspaces: def_slide_workspaces(),
            sidebar_wide: true,
        }
    }
}

fn xdg_user_dir(key: &str, fallback: &str) -> String {
    let home = std::env::var("HOME").unwrap_or_else(|_| String::from("/tmp"));
    let cfg_home = std::env::var("XDG_CONFIG_HOME")
        .ok()
        .filter(|x| !x.is_empty())
        .unwrap_or_else(|| format!("{}/.config", home));
    if let Ok(text) = std::fs::read_to_string(format!("{}/user-dirs.dirs", cfg_home)) {
        let prefix = format!("{}=", key);
        for line in text.lines() {
            let line = line.trim();
            if let Some(v) = line.strip_prefix(prefix.as_str()) {
                let v = v.trim().trim_matches('"').replace("$HOME", &home);
                if !v.is_empty() && v != home {
                    return v;
                }
            }
        }
    }
    format!("{}/{}", home, fallback)
}

pub fn default_dirs() -> Vec<String> {
    let pictures = xdg_user_dir("XDG_PICTURES_DIR", "Pictures");
    let videos = xdg_user_dir("XDG_VIDEOS_DIR", "Videos");
    let all = vec![
        format!("{}/Wallpapers", pictures),
        format!("{}/LiveWalls", videos),
    ];
    let found: Vec<String> = all
        .iter()
        .filter(|d| PathBuf::from(d).is_dir())
        .cloned()
        .collect();
    if found.is_empty() {
        all
    } else {
        found
    }
}

impl Config {
    pub fn dir() -> PathBuf {
        if let Some(x) = std::env::var_os("XDG_CONFIG_HOME") {
            if !x.is_empty() {
                return PathBuf::from(x).join("oozewalls");
            }
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| String::from("."));
        PathBuf::from(home).join(".config/oozewalls")
    }

    pub fn file() -> PathBuf {
        Self::dir().join("config.json")
    }

    pub fn load() -> Self {
        let p = Self::file();
        if let Ok(text) = std::fs::read_to_string(&p) {
            if let Ok(mut c) = serde_json::from_str::<Config>(&text) {
                if c.dirs.is_empty() {
                    c.dirs = default_dirs();
                }
                c.volume = c.volume.min(100);
                c.favorites.sort();
                c.favorites.dedup();
                if c.language != "en" && c.language != "es" {
                    c.language = def_language();
                }
                if c.hwdec.is_empty() {
                    c.hwdec = def_hwdec();
                }
                c.ram_budget_mb = clamp_ram_budget(c.ram_budget_mb);
                if c.layer.is_empty() {
                    c.layer = def_layer();
                }
                if !STATIC_BACKENDS.contains(&c.static_backend.as_str()) {
                    c.static_backend = def_static_backend();
                }
                if !crate::matugen::SCHEMES.iter().any(|(n, _)| *n == c.scheme) {
                    c.scheme = def_scheme();
                }
                if c.palette_mode != "light" {
                    c.palette_mode = def_pmode();
                }
                c.source_index = c.source_index.min(9);
                if !crate::transition::is_valid(&c.transition) {
                    c.transition = def_transition();
                }
                c.transition_ms = crate::transition::clamp_ms(c.transition_ms);
                c.slide_zoom = crate::slide::clamp_zoom(c.slide_zoom);
                c.slide_ms = crate::slide::clamp_ms(c.slide_ms);
                c.slide_workspaces = crate::slide::clamp_workspaces(c.slide_workspaces);
                if !crate::slide::is_direction(&c.slide_direction) {
                    c.slide_direction = def_slide_direction();
                }
                if !crate::slide::is_easing(&c.slide_easing) {
                    c.slide_easing = def_slide_easing();
                }
                return c;
            }
        }
        Self::default()
    }

    pub fn save(&self) -> Result<(), String> {
        let dir = Self::dir();
        std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
        let text = serde_json::to_string_pretty(self).map_err(|e| e.to_string())?;
        let tmp = dir.join(format!("config.json.tmp.{}", std::process::id()));
        std::fs::write(&tmp, text).map_err(|e| e.to_string())?;
        std::fs::rename(&tmp, Self::file()).map_err(|e| e.to_string())?;
        Ok(())
    }

    pub fn colors_path(&self) -> PathBuf {
        if !self.colors_file.is_empty() {
            return PathBuf::from(&self.colors_file);
        }
        let home = std::env::var("HOME").unwrap_or_else(|_| String::from("."));
        PathBuf::from(home).join(".cache/oozeshell/colors.json")
    }

    pub fn scaling_for(&self, output: &str) -> String {
        self.scaling
            .get(output)
            .cloned()
            .unwrap_or_else(|| String::from("fit"))
    }
}
