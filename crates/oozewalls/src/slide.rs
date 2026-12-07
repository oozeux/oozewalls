// SECCION: SLIDEVIEW GEOMETRIA EASING CANVAS WORKSPACES
// IPC: GO CFG (bgsock) workspace slide_zoom slide_direction slide_ms slide_easing slide_reverse slide_workspaces hyprland-socket2 niri-event-stream umbriel-subscribe
use std::collections::HashMap;
use std::io::{BufRead, BufReader};
use std::os::unix::net::UnixStream;
use std::path::PathBuf;
use std::process::{Command, Stdio};

// ---------------------------------------------------------- BLOQUE: LIMITES

pub const MODE: &str = "slide";
pub const ZOOM_MIN: u32 = 100;
pub const ZOOM_MAX: u32 = 200;
pub const ZOOM_DEFAULT: u32 = 130;
pub const MS_MIN: u32 = 100;
pub const MS_MAX: u32 = 3000;
pub const MS_DEFAULT: u32 = 500;
pub const WORKSPACES_MIN: u32 = 2;
pub const WORKSPACES_MAX: u32 = 32;
pub const WORKSPACES_DEFAULT: u32 = 5;
pub const DIRECTION_DEFAULT: &str = "auto";
pub const EASING_DEFAULT: &str = "ease-out";

pub const DIRECTIONS: &[(&str, &str, &str)] = &[
    ("auto", "Automática", "Automatic"),
    ("horizontal", "Horizontal", "Horizontal"),
    ("vertical", "Vertical", "Vertical"),
];

pub const EASINGS: &[(&str, &str, &str)] = &[
    ("linear", "Lineal", "Linear"),
    ("ease-in", "Entrada suave", "Ease in"),
    ("ease-out", "Salida suave", "Ease out"),
    ("ease-in-out", "Entrada y salida", "Ease in-out"),
    ("ease-out-expo", "Salida exponencial", "Ease out expo"),
];

pub fn clamp_zoom(v: u32) -> u32 {
    v.clamp(ZOOM_MIN, ZOOM_MAX)
}

pub fn clamp_ms(v: u32) -> u32 {
    v.clamp(MS_MIN, MS_MAX)
}

pub fn clamp_workspaces(v: u32) -> u32 {
    v.clamp(WORKSPACES_MIN, WORKSPACES_MAX)
}

pub fn is_direction(v: &str) -> bool {
    DIRECTIONS.iter().any(|(k, _, _)| *k == v)
}

pub fn is_easing(v: &str) -> bool {
    EASINGS.iter().any(|(k, _, _)| *k == v)
}

pub fn direction_label(id: &str, en: bool) -> &'static str {
    label_in(DIRECTIONS, id, en)
}

pub fn easing_label(id: &str, en: bool) -> &'static str {
    label_in(EASINGS, id, en)
}

fn label_in(list: &'static [(&str, &str, &str)], id: &str, en: bool) -> &'static str {
    list.iter()
        .find(|(k, _, _)| *k == id)
        .map(|(_, es, ing)| if en { *ing } else { *es })
        .unwrap_or("")
}

pub fn non_slide(scaling: &str) -> &str {
    if scaling == MODE {
        "fill"
    } else {
        scaling
    }
}

// ---------------------------------------------------------- BLOQUE: PARAMS

#[derive(Debug, Clone, PartialEq)]
pub struct Params {
    pub zoom: u32,
    pub direction: String,
    pub ms: u32,
    pub easing: String,
    pub reverse: bool,
    pub workspaces: u32,
}

impl Params {
    pub fn from_config(cfg: &crate::config::Config) -> Self {
        Self {
            zoom: clamp_zoom(cfg.slide_zoom),
            direction: if is_direction(&cfg.slide_direction) {
                cfg.slide_direction.clone()
            } else {
                String::from(DIRECTION_DEFAULT)
            },
            ms: clamp_ms(cfg.slide_ms),
            easing: if is_easing(&cfg.slide_easing) {
                cfg.slide_easing.clone()
            } else {
                String::from(EASING_DEFAULT)
            },
            reverse: cfg.slide_reverse,
            workspaces: clamp_workspaces(cfg.slide_workspaces),
        }
    }

    pub fn load() -> Self {
        Self::from_config(&crate::config::Config::load())
    }
}

// ---------------------------------------------------------- BLOQUE: EASING

pub fn ease(name: &str, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    match name {
        "linear" => t,
        "ease-in" => t * t * t,
        "ease-out" => {
            let u = 1.0 - t;
            1.0 - u * u * u
        }
        "ease-out-expo" => {
            if t >= 1.0 {
                1.0
            } else {
                1.0 - 2f32.powf(-10.0 * t)
            }
        }
        _ => crate::transition::ease(t),
    }
}

// ------------------------------------------------------- BLOQUE: GEOMETRIA

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Axis {
    Horizontal,
    Vertical,
}

pub fn resolve_axis(direction: &str, iw: u32, ih: u32) -> Axis {
    match direction {
        "horizontal" => Axis::Horizontal,
        "vertical" => Axis::Vertical,
        _ => {
            if ih > iw {
                Axis::Vertical
            } else {
                Axis::Horizontal
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Geometry {
    pub axis: Axis,
    pub scale: f64,
    pub canvas_w: u32,
    pub canvas_h: u32,
    pub travel: u32,
}

pub fn geometry(iw: u32, ih: u32, pw: u32, ph: u32, zoom: u32, axis: Axis) -> Geometry {
    let cover = (pw as f64 / iw as f64).max(ph as f64 / ih as f64);
    let scale = cover * clamp_zoom(zoom) as f64 / 100.0;
    let canvas_w = ((iw as f64 * scale).ceil() as u32).max(pw);
    let canvas_h = ((ih as f64 * scale).ceil() as u32).max(ph);
    let travel = match axis {
        Axis::Horizontal => canvas_w - pw,
        Axis::Vertical => canvas_h - ph,
    };
    Geometry {
        axis,
        scale,
        canvas_w,
        canvas_h,
        travel,
    }
}

pub fn progress(index: usize, count: u32, reverse: bool) -> f32 {
    let last = (count.max(2) - 1) as f32;
    let i = ((index.max(1) - 1) as f32).min(last);
    let p = i / last;
    if reverse {
        1.0 - p
    } else {
        p
    }
}

pub fn index_from_id(id: i64) -> Option<usize> {
    if id < 1 {
        None
    } else {
        Some(id as usize)
    }
}

pub fn clamp_index(index: usize, count: u32) -> usize {
    index.clamp(1, count.max(2) as usize)
}

fn band(start_px: u32, len_px: u32, scale: f64, src_len: u32) -> (u32, u32, u32, u32) {
    let s0 = ((start_px as f64 / scale).floor() as u32).min(src_len.saturating_sub(1));
    let s1 = (((start_px + len_px) as f64 / scale).ceil() as u32)
        .min(src_len)
        .max(s0 + 1);
    let n = s1 - s0;
    let skip = (start_px as f64 - s0 as f64 * scale).round().max(0.0) as u32;
    let target = ((n as f64 * scale).round().max(1.0) as u32).max(skip + len_px);
    (s0, n, target, skip)
}

fn bgrx_window(rgb: &image::RgbImage, ox: u32, oy: u32, w: u32, h: u32) -> Vec<u8> {
    let rw = rgb.width() as usize;
    let src = rgb.as_raw();
    let mut out = vec![255u8; w as usize * h as usize * 4];
    for y in 0..h as usize {
        let srow = ((oy as usize + y) * rw + ox as usize) * 3;
        let drow = y * w as usize * 4;
        for x in 0..w as usize {
            let s = srow + x * 3;
            let d = drow + x * 4;
            out[d] = src[s + 2];
            out[d + 1] = src[s + 1];
            out[d + 2] = src[s];
        }
    }
    out
}

// ---------------------------------------------------------- BLOQUE: CANVAS

pub struct Canvas {
    pub file: String,
    pub pw: u32,
    pub ph: u32,
    pub zoom: u32,
    pub direction: String,
    pub geom: Geometry,
    data: Vec<u8>,
}

impl Canvas {
    pub fn build(file: &str, pw: u32, ph: u32, p: &Params) -> Result<Canvas, String> {
        use image::imageops::FilterType;
        let img = image::open(file).map_err(|e| format!("decodificar {}", e))?;
        let (iw, ih) = (img.width(), img.height());
        if iw == 0 || ih == 0 || pw == 0 || ph == 0 {
            return Err(String::from("imagen o salida sin tamaño"));
        }
        let axis = resolve_axis(&p.direction, iw, ih);
        let g = geometry(iw, ih, pw, ph, p.zoom, axis);
        let data = match axis {
            Axis::Horizontal => {
                let (sy, sh, th, skip) = band((g.canvas_h - ph) / 2, ph, g.scale, ih);
                let part = img.crop_imm(0, sy, iw, sh);
                drop(img);
                let rgb = part
                    .resize_exact(g.canvas_w, th, FilterType::Lanczos3)
                    .to_rgb8();
                bgrx_window(&rgb, 0, skip, g.canvas_w, ph)
            }
            Axis::Vertical => {
                let (sx, sw, tw, skip) = band((g.canvas_w - pw) / 2, pw, g.scale, iw);
                let part = img.crop_imm(sx, 0, sw, ih);
                drop(img);
                let rgb = part
                    .resize_exact(tw, g.canvas_h, FilterType::Lanczos3)
                    .to_rgb8();
                bgrx_window(&rgb, skip, 0, pw, g.canvas_h)
            }
        };
        Ok(Canvas {
            file: file.to_string(),
            pw,
            ph,
            zoom: p.zoom,
            direction: p.direction.clone(),
            geom: g,
            data,
        })
    }

    pub fn matches(&self, file: &str, pw: u32, ph: u32, p: &Params) -> bool {
        self.file == file
            && self.pw == pw
            && self.ph == ph
            && self.zoom == p.zoom
            && self.direction == p.direction
    }

    pub fn offset_for(&self, index: usize, p: &Params) -> f32 {
        self.geom.travel as f32 * progress(index, p.workspaces, p.reverse)
    }

    pub fn blit(&self, dst: &mut [u8], offset: f32) {
        let (pw, ph) = (self.pw as usize, self.ph as usize);
        let off = offset.round().clamp(0.0, self.geom.travel as f32) as usize;
        match self.geom.axis {
            Axis::Horizontal => {
                let cw = self.geom.canvas_w as usize;
                let row = pw * 4;
                for y in 0..ph {
                    let s = y * cw * 4 + off * 4;
                    dst[y * row..y * row + row].copy_from_slice(&self.data[s..s + row]);
                }
            }
            Axis::Vertical => {
                let s = off * pw * 4;
                let n = pw * ph * 4;
                dst[..n].copy_from_slice(&self.data[s..s + n]);
            }
        }
    }

    pub fn base(&self, offset: f32) -> Vec<u8> {
        let mut out = vec![0u8; self.pw as usize * self.ph as usize * 4];
        self.blit(&mut out, offset);
        out
    }
}

// ------------------------------------------------------ BLOQUE: WORKSPACES

pub fn parse_hypr_monitors(text: &str) -> Vec<(String, i64)> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let Some(arr) = v.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter_map(|m| {
            let name = m.get("name")?.as_str()?.to_string();
            let id = m.get("activeWorkspace")?.get("id")?.as_i64()?;
            Some((name, id))
        })
        .collect()
}

pub fn parse_niri_workspaces(text: &str) -> Vec<(String, i64)> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let Some(arr) = v.as_array() else {
        return Vec::new();
    };
    arr.iter()
        .filter(|w| w.get("is_active").and_then(|x| x.as_bool()) == Some(true))
        .filter_map(|w| {
            let name = w.get("output")?.as_str()?.to_string();
            let idx = w.get("idx")?.as_i64()?;
            Some((name, idx))
        })
        .collect()
}

pub fn parse_umbriel_workspaces(text: &str) -> Vec<(String, i64)> {
    let Ok(v) = serde_json::from_str::<serde_json::Value>(text) else {
        return Vec::new();
    };
    let arr = match &v {
        serde_json::Value::Array(a) => Some(a),
        serde_json::Value::Object(o) => o
            .get("data")
            .or_else(|| o.get("ok"))
            .and_then(|x| x.as_array()),
        _ => None,
    };
    let Some(arr) = arr else {
        return Vec::new();
    };
    arr.iter()
        .filter(|w| w.get("active").and_then(|x| x.as_bool()) == Some(true))
        .filter_map(|w| {
            let name = w.get("output")?.as_str()?.to_string();
            let idx = w.get("index")?.as_i64()?;
            Some((name, idx))
        })
        .collect()
}

pub fn hypr_event_relevant(line: &str) -> bool {
    ["workspacev2>>", "focusedmonv2>>", "moveworkspacev2>>", "monitoraddedv2>>"]
        .iter()
        .any(|p| line.starts_with(p))
}

pub fn niri_event_relevant(line: &str) -> bool {
    line.contains("WorkspaceActivated") || line.contains("WorkspacesChanged")
}

pub fn query_indexes(compositor: &str) -> Vec<(String, usize)> {
    let (bin, args, parse): (&str, &[&str], fn(&str) -> Vec<(String, i64)>) = match compositor {
        "hyprland" => ("hyprctl", &["monitors", "-j"], parse_hypr_monitors),
        "niri" => ("niri", &["msg", "--json", "workspaces"], parse_niri_workspaces),
        "umbriel" => ("umbriel", &["workspaces", "--json"], parse_umbriel_workspaces),
        _ => return Vec::new(),
    };
    let Ok(out) = Command::new(bin)
        .args(args)
        .stdin(Stdio::null())
        .stderr(Stdio::null())
        .output()
    else {
        return Vec::new();
    };
    if !out.status.success() {
        return Vec::new();
    }
    parse(&String::from_utf8_lossy(&out.stdout))
        .into_iter()
        .filter_map(|(n, id)| index_from_id(id).map(|i| (n, i)))
        .collect()
}

pub fn current_indexes() -> Vec<(String, usize)> {
    query_indexes(&crate::outputs::detect_compositor())
}

fn hypr_socket2() -> Option<PathBuf> {
    let sig = std::env::var_os("HYPRLAND_INSTANCE_SIGNATURE")?;
    let rt = std::env::var_os("XDG_RUNTIME_DIR")?;
    Some(
        PathBuf::from(rt)
            .join("hypr")
            .join(sig)
            .join(".socket2.sock"),
    )
}

fn publish<F: Fn(String, usize)>(last: &mut HashMap<String, usize>, compositor: &str, emit: &F) {
    for (name, idx) in query_indexes(compositor) {
        if last.get(&name) != Some(&idx) {
            last.insert(name.clone(), idx);
            emit(name, idx);
        }
    }
}

pub fn spawn_watcher<F>(compositor: &str, emit: F) -> bool
where
    F: Fn(String, usize) + Send + 'static,
{
    let comp = compositor.to_string();
    match compositor {
        "hyprland" => {
            let Some(path) = hypr_socket2() else {
                return false;
            };
            let Ok(stream) = UnixStream::connect(path) else {
                return false;
            };
            std::thread::spawn(move || {
                let mut last: HashMap<String, usize> = query_indexes(&comp).into_iter().collect();
                for line in BufReader::new(stream).lines().map_while(Result::ok) {
                    if hypr_event_relevant(&line) {
                        publish(&mut last, &comp, &emit);
                    }
                }
            });
            true
        }
        "niri" => {
            let Ok(mut child) = Command::new("niri")
                .args(["msg", "--json", "event-stream"])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            else {
                return false;
            };
            let Some(out) = child.stdout.take() else {
                return false;
            };
            std::thread::spawn(move || {
                let mut last: HashMap<String, usize> = query_indexes(&comp).into_iter().collect();
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    if niri_event_relevant(&line) {
                        publish(&mut last, &comp, &emit);
                    }
                }
                let _ = child.kill();
                let _ = child.wait();
            });
            true
        }
        "umbriel" => {
            let Ok(mut child) = Command::new("umbriel")
                .args(["subscribe", "workspaces"])
                .stdin(Stdio::null())
                .stdout(Stdio::piped())
                .stderr(Stdio::null())
                .spawn()
            else {
                return false;
            };
            let Some(out) = child.stdout.take() else {
                return false;
            };
            std::thread::spawn(move || {
                let mut last: HashMap<String, usize> = query_indexes(&comp).into_iter().collect();
                for line in BufReader::new(out).lines().map_while(Result::ok) {
                    for (name, id) in parse_umbriel_workspaces(&line) {
                        let Some(idx) = index_from_id(id) else {
                            continue;
                        };
                        if last.get(&name) != Some(&idx) {
                            last.insert(name.clone(), idx);
                            emit(name, idx);
                        }
                    }
                }
                let _ = child.kill();
                let _ = child.wait();
            });
            true
        }
        _ => false,
    }
}

// ------------------------------------------------------------ BLOQUE: TESTS

#[cfg(test)]
mod tests {
    use super::*;

    fn params() -> Params {
        Params {
            zoom: 100,
            direction: String::from("auto"),
            ms: 500,
            easing: String::from("linear"),
            reverse: false,
            workspaces: 5,
        }
    }

    static FIXTURE_SEQ: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

    fn gradient(w: u32, h: u32, horizontal: bool) -> String {
        let mut img = image::RgbImage::new(w, h);
        for y in 0..h {
            for x in 0..w {
                let v = if horizontal {
                    x * 255 / (w - 1)
                } else {
                    y * 255 / (h - 1)
                } as u8;
                img.put_pixel(x, y, image::Rgb([v, 0, 0]));
            }
        }
        let path = std::env::temp_dir().join(format!(
            "oozewalls_slide_{}_{}_{}_{}_{}.png",
            std::process::id(),
            FIXTURE_SEQ.fetch_add(1, std::sync::atomic::Ordering::SeqCst),
            w,
            h,
            horizontal
        ));
        img.save(&path).unwrap();
        path.to_string_lossy().to_string()
    }

    fn red_at(buf: &[u8], pw: usize, x: usize, y: usize) -> u8 {
        buf[(y * pw + x) * 4 + 2]
    }

    #[test]
    fn auto_axis_follows_image_orientation() {
        assert_eq!(resolve_axis("auto", 4000, 1000), Axis::Horizontal);
        assert_eq!(resolve_axis("auto", 1000, 4000), Axis::Vertical);
        assert_eq!(resolve_axis("auto", 1000, 1000), Axis::Horizontal);
        assert_eq!(resolve_axis("vertical", 4000, 1000), Axis::Vertical);
        assert_eq!(resolve_axis("horizontal", 1000, 4000), Axis::Horizontal);
    }

    #[test]
    fn geometry_always_covers_the_screen() {
        for (iw, ih) in [(4000, 1000), (1000, 4000), (1920, 1080), (1080, 1920), (3000, 3000)] {
            for zoom in [100, 130, 200] {
                for axis in [Axis::Horizontal, Axis::Vertical] {
                    let g = geometry(iw, ih, 1920, 1080, zoom, axis);
                    assert!(g.canvas_w >= 1920 && g.canvas_h >= 1080);
                    let ratio = g.canvas_w as f64 / g.canvas_h as f64;
                    let want = iw as f64 / ih as f64;
                    assert!((ratio - want).abs() / want < 0.01, "{} {}", ratio, want);
                }
            }
        }
    }

    #[test]
    fn same_aspect_without_zoom_has_no_travel() {
        let g = geometry(3840, 2160, 1920, 1080, 100, Axis::Horizontal);
        assert_eq!(g.travel, 0);
        let g = geometry(3840, 2160, 1920, 1080, 130, Axis::Horizontal);
        assert_eq!(g.travel, 576);
    }

    #[test]
    fn progress_spans_workspaces_and_reverses() {
        assert_eq!(progress(1, 5, false), 0.0);
        assert_eq!(progress(3, 5, false), 0.5);
        assert_eq!(progress(5, 5, false), 1.0);
        assert_eq!(progress(9, 5, false), 1.0);
        assert_eq!(progress(0, 5, false), 0.0);
        assert_eq!(progress(1, 5, true), 1.0);
        assert_eq!(progress(5, 5, true), 0.0);
        assert_eq!(progress(1, 1, false), 0.0);
    }

    #[test]
    fn easing_endpoints_and_monotonic() {
        for (name, _, _) in EASINGS {
            assert!(ease(name, 0.0).abs() < 0.01, "{}", name);
            assert!((ease(name, 1.0) - 1.0).abs() < 1e-6, "{}", name);
            let mut prev = -1.0;
            for i in 0..=100 {
                let v = ease(name, i as f32 / 100.0);
                assert!(v >= prev && v <= 1.0 + 1e-6, "{} {}", name, i);
                prev = v;
            }
        }
        assert_eq!(ease("linear", 0.25), 0.25);
    }

    #[test]
    fn band_covers_requested_rows() {
        for (start, len, scale, src) in [
            (0u32, 1080u32, 1.0f64, 1080u32),
            (135, 1080, 1.3, 1080),
            (252, 1080, 0.9, 1512),
            (0, 720, 2.0, 360),
        ] {
            let (s0, n, target, skip) = band(start, len, scale, src);
            assert!(s0 + n <= src);
            assert!(skip + len <= target, "{} {} {}", skip, len, target);
            assert!((s0 as f64 * scale) <= start as f64 + 1.0);
        }
    }

    #[test]
    fn horizontal_canvas_pans_left_to_right() {
        let file = gradient(400, 100, true);
        let c = Canvas::build(&file, 160, 90, &params()).unwrap();
        assert_eq!(c.geom.axis, Axis::Horizontal);
        assert_eq!(c.geom.canvas_w, 360);
        assert_eq!(c.geom.travel, 200);
        let first = c.base(0.0);
        let last = c.base(c.geom.travel as f32);
        assert!(red_at(&first, 160, 0, 45) <= 2);
        assert!(red_at(&first, 160, 159, 45) < 160);
        assert!(red_at(&last, 160, 159, 45) >= 253);
        assert!(red_at(&last, 160, 0, 45) > 90);
        assert!(first.chunks_exact(4).all(|p| p[3] == 255));
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn vertical_canvas_pans_top_to_bottom() {
        let file = gradient(100, 400, false);
        let c = Canvas::build(&file, 160, 90, &params()).unwrap();
        assert_eq!(c.geom.axis, Axis::Vertical);
        let first = c.base(0.0);
        let last = c.base(c.geom.travel as f32);
        assert!(red_at(&first, 160, 80, 0) <= 2);
        assert!(red_at(&last, 160, 80, 89) >= 253);
        assert!(c.geom.travel > 0);
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn forced_axis_overrides_orientation() {
        let file = gradient(400, 100, true);
        let mut p = params();
        p.direction = String::from("vertical");
        p.zoom = 150;
        let c = Canvas::build(&file, 160, 90, &p).unwrap();
        assert_eq!(c.geom.axis, Axis::Vertical);
        assert!(c.geom.travel > 0);
        assert_eq!(c.base(0.0).len(), 160 * 90 * 4);
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn offset_is_clamped_and_matches_key() {
        let file = gradient(400, 100, true);
        let p = params();
        let c = Canvas::build(&file, 160, 90, &p).unwrap();
        assert_eq!(c.base(-50.0), c.base(0.0));
        assert_eq!(c.base(9999.0), c.base(c.geom.travel as f32));
        assert!(c.matches(&file, 160, 90, &p));
        let mut other = p.clone();
        other.zoom = 150;
        assert!(!c.matches(&file, 160, 90, &other));
        assert!(!c.matches(&file, 320, 90, &p));
        assert_eq!(c.offset_for(1, &p), 0.0);
        assert_eq!(c.offset_for(5, &p), c.geom.travel as f32);
        let mut rev = p.clone();
        rev.reverse = true;
        assert_eq!(c.offset_for(1, &rev), c.geom.travel as f32);
        let _ = std::fs::remove_file(file);
    }

    #[test]
    fn hyprland_monitors_json() {
        let text = r#"[{"id":0,"name":"DP-1","activeWorkspace":{"id":3,"name":"3"}},
            {"id":1,"name":"HDMI-A-1","activeWorkspace":{"id":-99,"name":"special"}},
            {"id":2,"name":"eDP-1"}]"#;
        let v = parse_hypr_monitors(text);
        assert_eq!(v, vec![(String::from("DP-1"), 3), (String::from("HDMI-A-1"), -99)]);
        assert_eq!(index_from_id(-99), None);
        assert_eq!(index_from_id(3), Some(3));
        assert!(parse_hypr_monitors("no es json").is_empty());
    }

    #[test]
    fn niri_workspaces_json() {
        let text = r#"[{"id":1,"idx":1,"name":null,"output":"DP-1","is_active":false},
            {"id":2,"idx":2,"name":null,"output":"DP-1","is_active":true},
            {"id":3,"idx":1,"name":"x","output":"HDMI-A-1","is_active":true},
            {"id":4,"idx":1,"name":"y","output":null,"is_active":true}]"#;
        let v = parse_niri_workspaces(text);
        assert_eq!(v, vec![(String::from("DP-1"), 2), (String::from("HDMI-A-1"), 1)]);
    }

    #[test]
    fn umbriel_workspaces_json() {
        let arr = r#"[{"id":"a","name":"1","index":1,"output":"DP-1","active":false,"focused":false},
            {"id":"b","name":"2","index":2,"output":"DP-1","active":true,"focused":true},
            {"id":"c","name":"WEB","index":1,"output":"DP-2","active":true,"focused":false}]"#;
        let want = vec![(String::from("DP-1"), 2), (String::from("DP-2"), 1)];
        assert_eq!(parse_umbriel_workspaces(arr), want);
        let ev = format!(r#"{{"event":"workspaces","data":{}}}"#, arr);
        assert_eq!(parse_umbriel_workspaces(&ev), want);
        let ok = format!(r#"{{"ok":{}}}"#, arr);
        assert_eq!(parse_umbriel_workspaces(&ok), want);
        assert!(parse_umbriel_workspaces("no es json").is_empty());
        assert!(parse_umbriel_workspaces(r#"{"event":"workspaces","data":[]}"#).is_empty());
    }

    #[test]
    fn event_filters() {
        assert!(hypr_event_relevant("workspacev2>>2,2"));
        assert!(hypr_event_relevant("focusedmonv2>>DP-1,3"));
        assert!(!hypr_event_relevant("activewindow>>kitty,kitty"));
        assert!(niri_event_relevant(r#"{"WorkspaceActivated":{"id":2,"focused":true}}"#));
        assert!(!niri_event_relevant(r#"{"WindowFocusChanged":{"id":null}}"#));
    }

    #[test]
    fn clamps_and_validation() {
        assert_eq!(clamp_zoom(50), ZOOM_MIN);
        assert_eq!(clamp_zoom(900), ZOOM_MAX);
        assert_eq!(clamp_ms(1), MS_MIN);
        assert_eq!(clamp_workspaces(1), WORKSPACES_MIN);
        assert_eq!(clamp_index(40, 5), 5);
        assert_eq!(clamp_index(0, 5), 1);
        assert!(is_direction("auto") && !is_direction("diagonal"));
        assert!(is_easing("ease-out") && !is_easing("bounce"));
        assert_eq!(non_slide("slide"), "fill");
        assert_eq!(non_slide("fit"), "fit");
    }
}
