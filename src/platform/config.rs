use crate::features::speech::SpeechSettings;
use crate::ui::theme::Appearance;
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

const APP_SETTINGS_FILE: &str = "app_settings.json";
const SPEECH_SETTINGS_FILE: &str = "speech_settings.json";
const DRAFT_FILE: &str = "draft.json";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub piper_binary_path: String,
    pub piper_models_dir: String,
    pub installed_piper_models: Vec<String>,
    pub system_voice_languages: Vec<String>,
    pub sample_rate: u32,
    pub strip_emojis: bool,
    pub strip_code_blocks: bool,
    pub default_save_prefix: String,
    pub appearance: Appearance,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            piper_binary_path: String::new(),
            piper_models_dir: String::new(),
            installed_piper_models: Vec::new(),
            system_voice_languages: vec!["es".to_string()],
            sample_rate: 22050,
            strip_emojis: true,
            strip_code_blocks: true,
            default_save_prefix: "WinTTS-".to_string(),
            appearance: Appearance::default(),
        }
    }
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct StoredDraft {
    pub file_path: Option<String>,
    pub file_name: String,
    pub content: String,
    pub dirty: bool,
}

pub fn app_data_dir() -> PathBuf {
    if let Ok(local) = std::env::var("LOCALAPPDATA") {
        if !local.trim().is_empty() {
            return PathBuf::from(local).join("WinTTS");
        }
    }
    if let Ok(xdg) = std::env::var("XDG_CONFIG_HOME") {
        if !xdg.trim().is_empty() {
            return PathBuf::from(xdg).join("wintts");
        }
    }
    if let Ok(home) = std::env::var("HOME") {
        if !home.trim().is_empty() {
            return PathBuf::from(home).join(".config").join("wintts");
        }
    }
    std::env::temp_dir().join("WinTTS")
}

pub fn piper_runtime_dir() -> PathBuf {
    app_data_dir().join("runtime").join("piper")
}

pub fn default_piper_models_dir() -> PathBuf {
    app_data_dir().join("piper").join("models")
}

pub fn cache_dir() -> PathBuf {
    app_data_dir().join("cache")
}

pub fn effective_piper_models_dir(configured: &str) -> String {
    let trimmed = configured.trim();
    if trimmed.is_empty() || trimmed.contains('%') {
        default_piper_models_dir().to_string_lossy().to_string()
    } else {
        trimmed.to_string()
    }
}

fn load_json_or_default<T: for<'de> Deserialize<'de> + Default>(path: &Path) -> T {
    let Ok(raw) = fs::read_to_string(path) else {
        return T::default();
    };
    serde_json::from_str(&raw).unwrap_or_default()
}

fn save_json<T: Serialize>(path: &Path, value: &T) -> Result<(), String> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)
            .map_err(|e| format!("No se pudo crear la carpeta de configuración: {e}"))?;
    }
    let body = serde_json::to_string_pretty(value)
        .map_err(|e| format!("No se pudo serializar la configuración: {e}"))?;
    fs::write(path, body).map_err(|e| format!("No se pudo guardar '{}': {e}", path.display()))
}

pub fn load_app_settings() -> AppSettings {
    load_json_or_default(&app_data_dir().join(APP_SETTINGS_FILE))
}

pub fn save_app_settings(settings: &AppSettings) -> Result<(), String> {
    save_json(&app_data_dir().join(APP_SETTINGS_FILE), settings)
}

pub fn load_speech_settings() -> SpeechSettings {
    load_json_or_default(&app_data_dir().join(SPEECH_SETTINGS_FILE))
}

pub fn save_speech_settings(settings: &SpeechSettings) -> Result<(), String> {
    save_json(&app_data_dir().join(SPEECH_SETTINGS_FILE), settings)
}

pub fn load_draft() -> Option<StoredDraft> {
    let path = app_data_dir().join(DRAFT_FILE);
    let raw = fs::read_to_string(path).ok()?;
    let draft: StoredDraft = serde_json::from_str(&raw).ok()?;
    if draft.content.is_empty() {
        None
    } else {
        Some(draft)
    }
}

pub fn save_draft(draft: &StoredDraft) -> Result<(), String> {
    save_json(&app_data_dir().join(DRAFT_FILE), draft)
}

#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
pub struct SavedWindowBounds {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
    #[serde(default)]
    pub maximized: bool,
}

const WINDOW_ASPECT: f32 = 3.0 / 2.0;

pub fn tamano_inicial_3_2(
    alto_pantalla: gpui_kit::Pixels,
    area: gpui_kit::Size<gpui_kit::Pixels>,
    minimo: gpui_kit::Size<gpui_kit::Pixels>,
) -> gpui_kit::Size<gpui_kit::Pixels> {
    let alto_preferido = alto_pantalla * (2.0 / 3.0);
    let alto_minimo = minimo.height.max(minimo.width / WINDOW_ASPECT);
    let alto_maximo = area.height.min(area.width / WINDOW_ASPECT);
    let alto = alto_preferido.max(alto_minimo).min(alto_maximo);
    gpui_kit::size(
        (alto * WINDOW_ASPECT).max(minimo.width),
        alto.max(minimo.height),
    )
    .min(&area)
}

pub fn resolve_window_bounds(min_w: f32, min_h: f32, cx: &gpui_kit::App) -> (gpui_kit::WindowBounds, bool) {
    use gpui_kit::{Bounds, WindowBounds, point, px, size};
    let minimo = size(px(min_w), px(min_h));
    let default_bounds = cx.primary_display().map_or_else(
        || Bounds::centered(None, size(px(1080.0_f32.max(min_w)), px(720.0_f32.max(min_h))), cx),
        |monitor| {
            let area = monitor.visible_bounds();
            let b = monitor.bounds().size;
            let tamano = tamano_inicial_3_2(b.width.min(b.height), area.size, minimo);
            Bounds::centered_at(area.center(), tamano)
        },
    );
    let path = app_data_dir().join("window_state.json");
    let Ok(raw) = fs::read_to_string(path) else {
        return (WindowBounds::Windowed(default_bounds), true);
    };
    let Ok(saved) = serde_json::from_str::<SavedWindowBounds>(&raw) else {
        return (WindowBounds::Windowed(default_bounds), true);
    };
    let w = saved.width.max(min_w);
    let h = saved.height.max(min_h);
    let restored = cx
        .displays()
        .into_iter()
        .find_map(|d| {
            let db = d.bounds();
            let dx = f32::from(db.origin.x);
            let dy = f32::from(db.origin.y);
            let dw = f32::from(db.size.width);
            let dh = f32::from(db.size.height);
            let ix0 = saved.x.max(dx);
            let iy0 = saved.y.max(dy);
            let ix1 = (saved.x + w).min(dx + dw);
            let iy1 = (saved.y + h).min(dy + dh);
            if saved.y >= dy && (ix1 - ix0) >= 120.0 && (iy1 - iy0) >= 80.0 {
                Some(Bounds {
                    origin: point(px(saved.x), px(saved.y)),
                    size: size(px(w.min(dw).max(min_w)), px(h.min(dh).max(min_h))),
                })
            } else {
                None
            }
        });

    if saved.maximized {
        (WindowBounds::Maximized(restored.unwrap_or(default_bounds)), false)
    } else {
        match restored {
            Some(bounds) => (WindowBounds::Windowed(bounds), false),
            None => (WindowBounds::Windowed(default_bounds), true),
        }
    }
}

#[cfg(windows)]
pub fn ajustar_marco_inicial(
    window: &gpui_kit::Window,
    cx: &gpui_kit::App,
    min_w: f32,
    min_h: f32,
) {
    use gpui_kit::{px, size};
    use raw_window_handle::{HasWindowHandle, RawWindowHandle};

    if window.is_maximized() {
        return;
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct Rect {
        left: i32,
        top: i32,
        right: i32,
        bottom: i32,
    }
    #[repr(C)]
    struct MonitorInfo {
        cb_size: u32,
        rc_monitor: Rect,
        rc_work: Rect,
        dw_flags: u32,
    }
    const MONITOR_DEFAULTTONEAREST: u32 = 2;
    const DWMWA_EXTENDED_FRAME_BOUNDS: u32 = 9;
    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_NOACTIVATE: u32 = 0x0010;
    #[link(name = "user32")]
    unsafe extern "system" {
        fn MonitorFromWindow(hwnd: isize, dw_flags: u32) -> isize;
        fn GetMonitorInfoW(hmonitor: isize, lpmi: *mut MonitorInfo) -> i32;
        fn GetWindowRect(hwnd: isize, lp_rect: *mut Rect) -> i32;
        fn GetClientRect(hwnd: isize, lp_rect: *mut Rect) -> i32;
        fn SetWindowPos(hwnd: isize, insert_after: isize, x: i32, y: i32, cx: i32, cy: i32, flags: u32) -> i32;
    }
    #[link(name = "dwmapi")]
    unsafe extern "system" {
        fn DwmGetWindowAttribute(hwnd: isize, dw_attribute: u32, pv_attribute: *mut Rect, cb_attribute: u32) -> i32;
    }

    let Ok(handle) = HasWindowHandle::window_handle(window) else {
        return;
    };
    let RawWindowHandle::Win32(handle) = handle.as_raw() else {
        return;
    };
    let hwnd = handle.hwnd.get();
    let mut monitor = MonitorInfo {
        cb_size: std::mem::size_of::<MonitorInfo>() as u32,
        rc_monitor: Rect::default(),
        rc_work: Rect::default(),
        dw_flags: 0,
    };
    let mut exterior = Rect::default();
    let mut marco = Rect::default();
    let mut cliente = Rect::default();
    let escala = window.scale_factor();
    unsafe {
        let pantalla = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        if pantalla == 0
            || GetMonitorInfoW(pantalla, &mut monitor) == 0
            || GetWindowRect(hwnd, &mut exterior) == 0
            || GetClientRect(hwnd, &mut cliente) == 0
            || DwmGetWindowAttribute(
                hwnd,
                DWMWA_EXTENDED_FRAME_BOUNDS,
                &mut marco,
                std::mem::size_of::<Rect>() as u32,
            ) != 0
        {
            return;
        }
        let area = monitor.rc_work;
        let ancho_area = area.right - area.left;
        let alto_area = area.bottom - area.top;
        let ancho_marco = marco.right - marco.left;
        let alto_marco = marco.bottom - marco.top;
        let mon_w = monitor.rc_monitor.right - monitor.rc_monitor.left;
        let mon_h = monitor.rc_monitor.bottom - monitor.rc_monitor.top;
        let tamano = tamano_inicial_3_2(
            px(mon_w.min(mon_h) as f32),
            size(px(ancho_area as f32), px(alto_area as f32)),
            size(
                px(min_w) * escala + px((ancho_marco - cliente.right) as f32),
                px(min_h) * escala + px((alto_marco - cliente.bottom) as f32),
            ),
        );
        let ancho = f32::from(tamano.width).round() as i32;
        let alto = f32::from(tamano.height).round() as i32;
        let win_x = area.left + (ancho_area - ancho) / 2 + exterior.left - marco.left;
        let win_y = area.top + (alto_area - alto) / 2 + exterior.top - marco.top;
        let win_w = ancho + (exterior.right - exterior.left) - ancho_marco;
        let win_h = alto + (exterior.bottom - exterior.top) - alto_marco;
        cx.foreground_executor()
            .spawn(async move {
                let _ = SetWindowPos(
                    hwnd,
                    0,
                    win_x,
                    win_y,
                    win_w,
                    win_h,
                    SWP_NOACTIVATE | SWP_NOZORDER,
                );
            })
            .detach();
    }
}

pub fn save_window_bounds(window: &gpui_kit::Window, min_w: f32, min_h: f32) {
    let path = app_data_dir().join("window_state.json");
    let maximized = window.is_maximized();
    let prev = fs::read_to_string(&path)
        .ok()
        .and_then(|s| serde_json::from_str::<SavedWindowBounds>(&s).ok());
    let state = if maximized {
        if let Some(mut p) = prev {
            p.maximized = true;
            p
        } else {
            let b = window.window_bounds().get_bounds();
            let w = f32::from(b.size.width);
            let h = f32::from(b.size.height);
            if w >= min_w && h >= min_h {
                SavedWindowBounds {
                    x: f32::from(b.origin.x),
                    y: f32::from(b.origin.y),
                    width: w,
                    height: h,
                    maximized: true,
                }
            } else {
                SavedWindowBounds {
                    x: 0.0,
                    y: 0.0,
                    width: 1080.0_f32.max(min_w),
                    height: 720.0_f32.max(min_h),
                    maximized: true,
                }
            }
        }
    } else {
        let b = window.bounds();
        SavedWindowBounds {
            x: f32::from(b.origin.x),
            y: f32::from(b.origin.y),
            width: f32::from(b.size.width).max(min_w),
            height: f32::from(b.size.height).max(min_h),
            maximized: false,
        }
    };
    let _ = save_json(&path, &state);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_app_settings_in_temp_file() {
        let path = std::env::temp_dir().join("wintts_test_settings.json");
        let mut settings = AppSettings::default();
        settings.sample_rate = 44100;
        settings.default_save_prefix = "Nota-".into();
        save_json(&path, &settings).unwrap();
        let loaded: AppSettings = load_json_or_default(&path);
        assert_eq!(loaded, settings);
        let _ = fs::remove_file(&path);
    }

    #[test]
    fn tamano_inicial_3_2_respeta_minimo_wintts() {
        use gpui_kit::{px, size};
        let min_4k = size(px(860.0 * 1.75), px(620.0 * 1.75));
        assert_eq!(
            tamano_inicial_3_2(px(2160.0), size(px(3756.0), px(2160.0)), min_4k),
            size(px(2160.0), px(1440.0))
        );
        let min_fhd = size(px(860.0), px(620.0));
        assert_eq!(
            tamano_inicial_3_2(px(1080.0), size(px(1920.0), px(1032.0)), min_fhd),
            size(px(1080.0), px(720.0))
        );
    }
}
