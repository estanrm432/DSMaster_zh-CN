use std::sync::Arc;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::thread;
use std::time::{Duration, Instant};

use parking_lot::Mutex;

use windows::Win32::Foundation::{COLORREF, HWND, LPARAM, LRESULT, POINT, RECT, SIZE, WPARAM};
use windows::Win32::Graphics::Gdi::{
    AC_SRC_ALPHA, AC_SRC_OVER, BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLENDFUNCTION,
    CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, ReleaseDC,
    SelectObject,
};
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, GetMessageW,
    GetSystemMetrics, MSG, PM_REMOVE, PeekMessageW, PostMessageW, PostQuitMessage, RegisterClassW,
    SM_CXSCREEN, SPI_GETWORKAREA, SW_SHOWNOACTIVATE, SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS,
    ShowWindow, SystemParametersInfoW, TranslateMessage, ULW_ALPHA, UpdateLayeredWindow, WM_CLOSE,
    WM_DESTROY, WM_LBUTTONUP, WM_RBUTTONUP, WNDCLASSW, WS_EX_LAYERED, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};
use windows::core::PCWSTR;

use crate::engine::profiles_store::ControllerAppearance;
use crate::protocol::{BatteryStatus, Transport};

const SVG_DUALSENSE_WHITE: &str = include_str!("../../assets/toast_svgs/dualsense white.svg");
const SVG_DUALSENSE_BLACK: &str = include_str!("../../assets/toast_svgs/dualsense black.svg");
const SVG_EDGE_WHITE: &str = include_str!("../../assets/toast_svgs/edge white.svg");
const SVG_EDGE_BLACK: &str = include_str!("../../assets/toast_svgs/edge black.svg");
const NOTIFY_WAV_BYTES: &[u8] = include_bytes!("../../assets/notify.wav");
const FONT_DMSANS_500: &[u8] = include_bytes!("../../assets/fonts/DMSans-500.ttf");
const FONT_DMSANS_600: &[u8] = include_bytes!("../../assets/fonts/DMSans-600.ttf");

const TOAST_CLASS_NAME: &str = "DSMasterToastPopup";
const CANVAS_W: f32 = 442.0;
const CANVAS_H: f32 = 96.0;
const SLIDE_DISTANCE_LOGICAL: f32 = 56.0;
const MARGIN_RIGHT_LOGICAL: f32 = 20.0;
const MARGIN_TOP_LOGICAL: f32 = 20.0;

const ENTER_MS: f32 = 300.0;
const HOLD_MS: f32 = 3100.0;
const EXIT_MS: f32 = 300.0;
const TOTAL_MS: f32 = ENTER_MS + HOLD_MS + EXIT_MS;

const SND_ASYNC: u32 = 0x0001;
const SND_NODEFAULT: u32 = 0x0002;
const SND_MEMORY: u32 = 0x0004;

static ACTIVE_TOAST_HWND: AtomicIsize = AtomicIsize::new(0);
/// Holds the most recently scaled WAV buffer alive while `PlaySoundW(SND_MEMORY | SND_ASYNC)`
/// reads from it asynchronously. Always stop playback before mutating this buffer.
static SCALED_WAV_BUF: Mutex<Vec<u8>> = Mutex::new(Vec::new());

#[link(name = "winmm")]
unsafe extern "system" {
    fn PlaySoundW(psz_sound: *const u8, hmod: isize, fdw_sound: u32) -> i32;
}

/// Converts a 0..=100 UI volume percentage to a linear PCM amplitude gain using a
/// perceptual cubic taper (`(vol / 100)^3`), so 50% sounds roughly half/quarter as loud
/// (-18 dB) rather than barely quieter (-6 dB).
#[inline]
pub fn volume_percent_to_gain(volume_percent: u8) -> f32 {
    let t = (volume_percent.min(100) as f32) / 100.0;
    t * t * t
}

/// Scales the 16-bit PCM sample data in a standard RIFF/WAVE buffer by `volume_percent` (0..=100).
pub fn scale_wav_pcm16(wav: &[u8], volume_percent: u8) -> Vec<u8> {
    let mut out = wav.to_vec();
    let vol = volume_percent.min(100);
    if vol == 100 || out.len() < 12 || &out[0..4] != b"RIFF" || &out[8..12] != b"WAVE" {
        return out;
    }

    let gain = volume_percent_to_gain(vol);
    let mut is_pcm16 = false;
    let mut offset = 12usize;

    while offset + 8 <= out.len() {
        let chunk_id = [
            out[offset],
            out[offset + 1],
            out[offset + 2],
            out[offset + 3],
        ];
        let chunk_size = u32::from_le_bytes([
            out[offset + 4],
            out[offset + 5],
            out[offset + 6],
            out[offset + 7],
        ]) as usize;
        let data_start = offset + 8;
        let data_end = data_start.saturating_add(chunk_size).min(out.len());

        if &chunk_id == b"fmt " && data_end - data_start >= 16 {
            let audio_format = u16::from_le_bytes([out[data_start], out[data_start + 1]]);
            let bits_per_sample = u16::from_le_bytes([out[data_start + 14], out[data_start + 15]]);
            is_pcm16 = audio_format == 1 && bits_per_sample == 16;
        } else if &chunk_id == b"data" && is_pcm16 {
            for sample_bytes in out[data_start..data_end].chunks_exact_mut(2) {
                let sample = i16::from_le_bytes([sample_bytes[0], sample_bytes[1]]);
                let scaled = ((sample as f32) * gain)
                    .round()
                    .clamp(i16::MIN as f32, i16::MAX as f32) as i16;
                sample_bytes.copy_from_slice(&scaled.to_le_bytes());
            }
            break;
        }

        let padded = chunk_size.saturating_add(chunk_size & 1);
        offset = match data_start.checked_add(padded) {
            Some(next) if next > offset => next,
            _ => break,
        };
    }

    out
}

/// Plays the embedded notification chime asynchronously at `volume_percent` (0..=100).
pub fn play_notify_sound(volume_percent: u8) {
    let vol = volume_percent.min(100);
    if vol == 0 {
        return;
    }

    let mut buf = SCALED_WAV_BUF.lock();
    if vol == 100 {
        unsafe {
            let _ = PlaySoundW(
                NOTIFY_WAV_BYTES.as_ptr(),
                0,
                SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
            );
        }
        return;
    }

    unsafe {
        // Stop any in-flight async playback before replacing the shared memory buffer.
        let _ = PlaySoundW(std::ptr::null(), 0, 0);
    }
    *buf = scale_wav_pcm16(NOTIFY_WAV_BYTES, vol);
    unsafe {
        let _ = PlaySoundW(
            buf.as_ptr(),
            0,
            SND_MEMORY | SND_ASYNC | SND_NODEFAULT,
        );
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastKind {
    Connected,
    Disconnected,
    LowBattery,
}

#[derive(Debug, Clone)]
pub struct ToastPayload {
    pub is_edge: bool,
    pub appearance: ControllerAppearance,
    pub kind: ToastKind,
    #[allow(dead_code)]
    pub transport: Transport,
    pub battery_percent: Option<u8>,
    pub battery_status: BatteryStatus,
    /// Lightbar LED RGB color to tint the SVG LEDs when connected.
    pub led_rgb: [u8; 3],
    pub play_sound: bool,
    /// Notification chime volume percentage (0..=100, default 100).
    pub sound_volume_percent: u8,
    /// Visual scale percentage (50..=200, default 100).
    pub scale_percent: u16,
}

fn to_wide_null(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn format_hex(rgb: [u8; 3]) -> String {
    format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2])
}

fn lighten_rgb(rgb: [u8; 3], amount: f32) -> [u8; 3] {
    [
        (rgb[0] as f32 + (255.0 - rgb[0] as f32) * amount)
            .round()
            .clamp(0.0, 255.0) as u8,
        (rgb[1] as f32 + (255.0 - rgb[1] as f32) * amount)
            .round()
            .clamp(0.0, 255.0) as u8,
        (rgb[2] as f32 + (255.0 - rgb[2] as f32) * amount)
            .round()
            .clamp(0.0, 255.0) as u8,
    ]
}

fn darken_rgb(rgb: [u8; 3], factor: f32) -> [u8; 3] {
    [
        (rgb[0] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        (rgb[1] as f32 * factor).round().clamp(0.0, 255.0) as u8,
        (rgb[2] as f32 * factor).round().clamp(0.0, 255.0) as u8,
    ]
}

/// Replaces the template lightbar LED gradient colors in the DualSense SVGs with the
/// active lightbar RGB (or a dimmed off-state when disconnected).
pub fn tint_controller_svg(svg_template: &str, led_rgb: Option<[u8; 3]>) -> String {
    match led_rgb {
        Some(rgb) => {
            let hi = format_hex(lighten_rgb(rgb, 0.35));
            let mid = format_hex(rgb);
            let lo = format_hex(darken_rgb(rgb, 0.72));
            svg_template
                .replace("#4d88ff", &hi)
                .replace("#1f5cff", &mid)
                .replace("#1540d6", &lo)
        }
        None => svg_template
            .replace("#4d88ff", "#343946")
            .replace("#1f5cff", "#252934")
            .replace("#1540d6", "#1a1d26")
            .replace("#e6f0ff", "#2e3340")
            .replace("#eef4ff", "#2e3340"),
    }
}

fn select_svg_template(appearance: ControllerAppearance, detected_is_edge: bool) -> &'static str {
    let (use_edge, use_black) = appearance.resolve(detected_is_edge);
    match (use_edge, use_black) {
        (true, true) => SVG_EDGE_BLACK,
        (true, false) => SVG_EDGE_WHITE,
        (false, true) => SVG_DUALSENSE_BLACK,
        (false, false) => SVG_DUALSENSE_WHITE,
    }
}

/// Windows system fonts that carry Simplified Chinese glyphs, probed in order.
/// The toast banner text is rendered through resvg, whose font database only
/// contains the bundled DM Sans faces, so a CJK fallback has to be added
/// explicitly or Chinese banner text would render as empty boxes.
const CJK_FALLBACK_FONTS: [&str; 5] = [
    r"C:\Windows\Fonts\msyh.ttc",
    r"C:\Windows\Fonts\msyhbd.ttc",
    r"C:\Windows\Fonts\simhei.ttf",
    r"C:\Windows\Fonts\simsun.ttc",
    r"C:\Windows\Fonts\Deng.ttf",
];

fn build_fontdb() -> Arc<resvg::usvg::fontdb::Database> {
    static FONTDB: std::sync::OnceLock<Arc<resvg::usvg::fontdb::Database>> =
        std::sync::OnceLock::new();
    FONTDB
        .get_or_init(|| {
            let mut db = resvg::usvg::fontdb::Database::new();
            db.load_font_data(FONT_DMSANS_500.to_vec());
            db.load_font_data(FONT_DMSANS_600.to_vec());
            for path in CJK_FALLBACK_FONTS {
                if std::path::Path::new(path).is_file() {
                    let _ = db.load_font_file(path);
                }
            }
            Arc::new(db)
        })
        .clone()
}

fn build_banner_svg(payload: &ToastPayload) -> String {
    let (use_edge, _) = payload.appearance.resolve(payload.is_edge);
    let model_name = if use_edge {
        "DualSense Edge"
    } else {
        "DualSense"
    };

    let (pill_stroke, pill_stroke_opacity, text_block, battery_block) = match payload.kind {
        ToastKind::Connected => {
            let title = format!("{model_name} 已连接");
            let charging = matches!(payload.battery_status, BatteryStatus::Charging);
            let pct = payload.battery_percent.unwrap_or(0).min(100);
            let fill_color = if charging {
                "#34d399"
            } else if pct > 40 {
                "#e2e8f0"
            } else if pct > 20 {
                "#fbbf24"
            } else {
                "#f87171"
            };
            let fill_w = (pct as f32 / 100.0 * 24.0).clamp(0.0, 24.0);
            let pct_label = match payload.battery_status {
                BatteryStatus::Charging => format!("{pct}%"),
                BatteryStatus::Full => "100%".to_owned(),
                BatteryStatus::Discharging if payload.battery_percent.is_some() => format!("{pct}%"),
                _ => String::new(),
            };
            let bolt = if charging {
                r##"<path d="M 392,32 L 388,38 L 391.5,38 L 390,43 L 394.5,37 L 391,37 Z" fill="#34d399" />"##
            } else {
                ""
            };
            let pct_svg = if pct_label.is_empty() {
                String::new()
            } else {
                format!(
                    r##"<text x="391" y="62" text-anchor="middle" font-family="DM Sans" font-weight="500" font-size="11.5" fill="#c8d0dc">{pct_label}</text>"##
                )
            };
            let text_svg = format!(
                r##"
            <text x="118" y="54" font-family="DM Sans" font-weight="600" font-size="17" fill="#f1f5f9">{title}</text>
            "##
            );
            let batt_svg = format!(
                r##"
            <g>
              <line x1="358" y1="26" x2="358" y2="70" stroke="#ffffff" stroke-opacity="0.22" stroke-width="1.2" />
              <rect x="375" y="31" width="30" height="15" rx="3.5" fill="#0b0d11" stroke="#b8c0ce" stroke-opacity="0.85" stroke-width="1.4" />
              <rect x="378" y="34" width="{fill_w:.1}" height="9" rx="1.5" fill="{fill_color}" />
              <rect x="406" y="35.5" width="2.8" height="6" rx="1.2" fill="#b8c0ce" fill-opacity="0.85" />
              {bolt}
              {pct_svg}
            </g>
            "##
            );
            ("#ffffff", "0.12", text_svg, batt_svg)
        }
        ToastKind::Disconnected => {
            let title = format!("{model_name} 未连接");
            let text_svg = format!(
                r##"
            <text x="118" y="54" font-family="DM Sans" font-weight="600" font-size="17" fill="#f1f5f9">{title}</text>
            "##
            );
            ("#ffffff", "0.12", text_svg, String::new())
        }
        ToastKind::LowBattery => {
            let title = format!("{model_name} 电量低");
            let pct = payload.battery_percent.unwrap_or(0).min(100);
            let fill_w = if pct == 0 {
                0.0
            } else {
                (pct as f32 / 100.0 * 24.0).clamp(2.5, 24.0)
            };
            let pct_svg = if payload.battery_percent.is_some() {
                format!(
                    r##"<text x="391" y="62" text-anchor="middle" font-family="DM Sans" font-weight="600" font-size="11.5" fill="#f87171">{pct}%</text>"##
                )
            } else {
                String::new()
            };
            let text_svg = format!(
                r##"
            <text x="118" y="43" font-family="DM Sans" font-weight="600" font-size="16" fill="#f1f5f9">{title}</text>
            <text x="118" y="63" font-family="DM Sans" font-weight="500" font-size="12.5" fill="#fca5a5">连接 USB 充电</text>
            "##
            );
            let batt_svg = format!(
                r##"
            <g>
              <line x1="358" y1="26" x2="358" y2="70" stroke="#f87171" stroke-opacity="0.28" stroke-width="1.2" />
              <rect x="375" y="31" width="30" height="15" rx="3.5" fill="#0b0d11" stroke="#f87171" stroke-opacity="0.9" stroke-width="1.4" />
              <rect x="378" y="34" width="{fill_w:.1}" height="9" rx="1.5" fill="#f87171" />
              <rect x="406" y="35.5" width="2.8" height="6" rx="1.2" fill="#f87171" fill-opacity="0.9" />
              {pct_svg}
            </g>
            "##
            );
            ("#f87171", "0.42", text_svg, batt_svg)
        }
    };

    format!(
        r##"<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {CANVAS_W} {CANVAS_H}" width="{CANVAS_W}" height="{CANVAS_H}">
  <defs>
    <linearGradient id="pill-bg" x1="0%" y1="0%" x2="0%" y2="100%">
      <stop offset="0%" stop-color="#171a22" stop-opacity="0.96" />
      <stop offset="100%" stop-color="#101218" stop-opacity="0.96" />
    </linearGradient>
    <filter id="pill-shadow" x="-6%" y="-14%" width="112%" height="136%">
      <feDropShadow dx="0" dy="3" stdDeviation="5" flood-color="#000000" flood-opacity="0.45" />
    </filter>
  </defs>
  <rect x="10" y="10" width="422" height="76" rx="14" fill="url(#pill-bg)" stroke="{pill_stroke}" stroke-opacity="{pill_stroke_opacity}" stroke-width="1" filter="url(#pill-shadow)" />
  {text_block}
  {battery_block}
</svg>"##
    )
}

/// Renders the entire PS5-style notification (pill + text + battery + controller SVG inside)
/// into a premultiplied RGBA `tiny_skia::Pixmap` with true per-pixel alpha transparency.
pub fn render_toast_pixmap(payload: &ToastPayload, scale: f32) -> Option<tiny_skia::Pixmap> {
    let w = (CANVAS_W * scale).round().max(1.0) as u32;
    let h = (CANVAS_H * scale).round().max(1.0) as u32;
    let mut pixmap = tiny_skia::Pixmap::new(w, h)?;

    let mut opts = resvg::usvg::Options::default();
    opts.fontdb = build_fontdb();

    // 1. Render the dark rounded pill, text, and (when connected) battery indicator.
    let banner_svg = build_banner_svg(payload);
    let banner_tree = resvg::usvg::Tree::from_str(&banner_svg, &opts).ok()?;
    let banner_tf = tiny_skia::Transform::from_scale(scale, scale);
    resvg::render(&banner_tree, banner_tf, &mut pixmap.as_mut());

    // 2. Render the controller SVG cleanly inside the left side of the pill.
    let led_for_svg = match payload.kind {
        ToastKind::Connected => Some(payload.led_rgb),
        ToastKind::Disconnected => None,
        ToastKind::LowBattery => Some([239, 68, 68]),
    };
    let template = select_svg_template(payload.appearance, payload.is_edge);
    let tinted = tint_controller_svg(template, led_for_svg);
    let ctrl_tree = resvg::usvg::Tree::from_str(&tinted, &resvg::usvg::Options::default()).ok()?;
    let ctrl_box_w = 88.0 * scale;
    let ctrl_box_h = 58.0 * scale;
    let ctrl_x = 20.0 * scale;
    let ctrl_y = 19.0 * scale;
    let ts = ctrl_tree.size();
    let cs = (ctrl_box_w / ts.width().max(1.0)).min(ctrl_box_h / ts.height().max(1.0));
    let tx = ctrl_x + (ctrl_box_w - ts.width() * cs) * 0.5;
    let ty = ctrl_y + (ctrl_box_h - ts.height() * cs) * 0.5;
    let ctrl_tf = tiny_skia::Transform::from_scale(cs, cs).post_translate(tx, ty);
    resvg::render(&ctrl_tree, ctrl_tf, &mut pixmap.as_mut());

    Some(pixmap)
}

/// Computes `(alpha 0..=255, slide_offset_px)` for slide-left fade-in / slide-right fade-out.
pub fn animation_frame(elapsed_ms: f32, slide_px: f32) -> (u8, i32) {
    if elapsed_ms < ENTER_MS {
        let p = (elapsed_ms / ENTER_MS).clamp(0.0, 1.0);
        let ease_out = 1.0 - (1.0 - p).powi(3);
        (
            (ease_out * 255.0).round().clamp(0.0, 255.0) as u8,
            (slide_px * (1.0 - ease_out)).round() as i32,
        )
    } else if elapsed_ms < ENTER_MS + HOLD_MS {
        (255, 0)
    } else {
        let p = ((elapsed_ms - ENTER_MS - HOLD_MS) / EXIT_MS).clamp(0.0, 1.0);
        let ease_in = p.powi(3);
        (
            ((1.0 - ease_in) * 255.0).round().clamp(0.0, 255.0) as u8,
            (slide_px * ease_in).round() as i32,
        )
    }
}

fn primary_work_area() -> RECT {
    let mut rc = RECT::default();
    let ok = unsafe {
        SystemParametersInfoW(
            SPI_GETWORKAREA,
            0,
            Some(&mut rc as *mut RECT as *mut core::ffi::c_void),
            SYSTEM_PARAMETERS_INFO_UPDATE_FLAGS(0),
        )
    };
    if ok.is_ok() && rc.right > rc.left && rc.bottom > rc.top {
        rc
    } else {
        let w = unsafe { GetSystemMetrics(SM_CXSCREEN) }.max(1920);
        RECT {
            left: 0,
            top: 0,
            right: w,
            bottom: 1080,
        }
    }
}

unsafe extern "system" fn toast_wnd_proc(
    hwnd: HWND,
    msg: u32,
    wparam: WPARAM,
    lparam: LPARAM,
) -> LRESULT {
    match msg {
        WM_LBUTTONUP | WM_RBUTTONUP | WM_CLOSE => {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            LRESULT(0)
        }
        WM_DESTROY => {
            unsafe { PostQuitMessage(0) };
            LRESULT(0)
        }
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

fn run_layered_toast(payload: ToastPayload) {
    let scale = 1.25f32 * (payload.scale_percent.clamp(50, 200) as f32 / 100.0);
    let Some(pixmap) = render_toast_pixmap(&payload, scale) else {
        return;
    };
    let width = pixmap.width() as i32;
    let height = pixmap.height() as i32;

    let hmod = unsafe { GetModuleHandleW(PCWSTR::null()) }.unwrap_or_default();
    let class_name = to_wide_null(TOAST_CLASS_NAME);
    let wc = WNDCLASSW {
        lpfnWndProc: Some(toast_wnd_proc),
        hInstance: hmod.into(),
        lpszClassName: PCWSTR(class_name.as_ptr()),
        ..Default::default()
    };
    unsafe {
        let _ = RegisterClassW(&wc);
    }

    let work = primary_work_area();
    let rest_x = work.right - width - (MARGIN_RIGHT_LOGICAL * scale).round() as i32;
    let rest_y = work.top + (MARGIN_TOP_LOGICAL * scale).round() as i32;
    let slide_px = SLIDE_DISTANCE_LOGICAL * scale;

    let Ok(hwnd) = (unsafe {
        CreateWindowExW(
            WS_EX_LAYERED | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            PCWSTR(class_name.as_ptr()),
            PCWSTR::null(),
            WS_POPUP,
            rest_x + slide_px.round() as i32,
            rest_y,
            width,
            height,
            None,
            None,
            Some(hmod.into()),
            None,
        )
    }) else {
        return;
    };

    let prev = ACTIVE_TOAST_HWND.swap(hwnd.0 as isize, Ordering::AcqRel);
    if prev != 0 {
        let prev_hwnd = HWND(prev as *mut core::ffi::c_void);
        unsafe {
            let _ = PostMessageW(Some(prev_hwnd), WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }

    // Create a 32-bit top-down premultiplied BGRA DIB section from the tiny-skia pixmap.
    let bmi = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: width,
            biHeight: -height, // top-down
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB.0,
            ..Default::default()
        },
        ..Default::default()
    };

    let screen_dc = unsafe { GetDC(None) };
    let mem_dc = unsafe { CreateCompatibleDC(Some(screen_dc)) };
    let mut bits_ptr: *mut core::ffi::c_void = std::ptr::null_mut();
    let Ok(hbmp) = (unsafe {
        CreateDIBSection(
            Some(screen_dc),
            &bmi,
            DIB_RGB_COLORS,
            &mut bits_ptr,
            None,
            0,
        )
    }) else {
        unsafe {
            let _ = DeleteDC(mem_dc);
            let _ = ReleaseDC(None, screen_dc);
            let _ = DestroyWindow(hwnd);
        }
        return;
    };

    if !bits_ptr.is_null() {
        let src = pixmap.data(); // premultiplied RGBA
        let dst = unsafe { std::slice::from_raw_parts_mut(bits_ptr as *mut u8, src.len()) };
        for (s, d) in src.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
            d[0] = s[2]; // B
            d[1] = s[1]; // G
            d[2] = s[0]; // R
            d[3] = s[3]; // A
        }
    }

    let old_obj = unsafe { SelectObject(mem_dc, hbmp.into()) };
    let src_pt = POINT { x: 0, y: 0 };
    let win_size = SIZE {
        cx: width,
        cy: height,
    };

    let apply_frame = |alpha: u8, offset_x: i32| {
        let dst_pt = POINT {
            x: rest_x + offset_x,
            y: rest_y,
        };
        let blend = BLENDFUNCTION {
            BlendOp: AC_SRC_OVER as u8,
            BlendFlags: 0,
            SourceConstantAlpha: alpha,
            AlphaFormat: AC_SRC_ALPHA as u8,
        };
        unsafe {
            let _ = UpdateLayeredWindow(
                hwnd,
                Some(screen_dc),
                Some(&dst_pt),
                Some(&win_size),
                Some(mem_dc),
                Some(&src_pt),
                COLORREF(0),
                Some(&blend),
                ULW_ALPHA,
            );
        }
    };

    apply_frame(0, slide_px.round() as i32);
    unsafe {
        let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE);
    }

    let started = Instant::now();
    let mut msg = MSG::default();
    let mut closed = false;

    loop {
        while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
            if msg.message == windows::Win32::UI::WindowsAndMessaging::WM_QUIT {
                closed = true;
                break;
            }
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if closed {
            break;
        }

        let elapsed = started.elapsed().as_secs_f32() * 1000.0;
        if elapsed >= TOTAL_MS {
            unsafe {
                let _ = DestroyWindow(hwnd);
            }
            while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
                unsafe {
                    let _ = TranslateMessage(&msg);
                    DispatchMessageW(&msg);
                }
            }
            break;
        }

        let (alpha, offset_x) = animation_frame(elapsed, slide_px);
        apply_frame(alpha, offset_x);

        let sleep_ms = if elapsed >= ENTER_MS && elapsed < ENTER_MS + HOLD_MS - 40.0 {
            30
        } else {
            16
        };
        thread::sleep(Duration::from_millis(sleep_ms));
    }

    let _ = ACTIVE_TOAST_HWND.compare_exchange(
        hwnd.0 as isize,
        0,
        Ordering::AcqRel,
        Ordering::Relaxed,
    );

    unsafe {
        SelectObject(mem_dc, old_obj);
        let _ = DeleteObject(hbmp.into());
        let _ = DeleteDC(mem_dc);
        let _ = ReleaseDC(None, screen_dc);
    }
}

/// Shows a per-pixel-transparent PS5-style notification banner in the top-right corner
/// with a slide-left fade-in and slide-right fade-out animation, plus optional sound effect.
pub fn show_toast_popup(payload: ToastPayload) {
    if payload.play_sound && payload.sound_volume_percent > 0 {
        play_notify_sound(payload.sound_volume_percent);
    }
    let _ = thread::Builder::new()
        .name("ds-toast".to_owned())
        .spawn(move || run_layered_toast(payload));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tint_controller_svg_replaces_led_gradient_colors() {
        let tinted = tint_controller_svg(SVG_EDGE_WHITE, Some([255, 0, 128]));
        assert!(!tinted.contains("#1f5cff"));
        assert!(tinted.contains("#ff0080"));
    }

    #[test]
    fn renders_connected_and_disconnected_toast_pixmaps() {
        for kind in [
            ToastKind::Connected,
            ToastKind::Disconnected,
            ToastKind::LowBattery,
        ] {
            for appearance in ControllerAppearance::ALL {
                let (battery_percent, battery_status) = match kind {
                    ToastKind::Connected => (Some(80), BatteryStatus::Discharging),
                    ToastKind::Disconnected => (None, BatteryStatus::Unknown),
                    ToastKind::LowBattery => (Some(15), BatteryStatus::Discharging),
                };
                let payload = ToastPayload {
                    is_edge: true,
                    appearance,
                    kind,
                    transport: Transport::Bluetooth,
                    battery_percent,
                    battery_status,
                    led_rgb: [31, 92, 255],
                    play_sound: false,
                    sound_volume_percent: 100,
                    scale_percent: 100,
                };
                let pm = render_toast_pixmap(&payload, 1.0).expect("toast pixmap should render");
                assert_eq!(pm.width(), CANVAS_W as u32);
                assert_eq!(pm.height(), CANVAS_H as u32);
                // Top-right outer corner must remain fully transparent (no DWM/background leak).
                let top_right_alpha = pm.data()[((pm.width() - 1) * 4 + 3) as usize];
                assert_eq!(top_right_alpha, 0);
            }
        }
    }

    #[test]
    fn low_battery_banner_svg_contains_warning_text_and_accent() {
        let edge_payload = ToastPayload {
            is_edge: true,
            appearance: ControllerAppearance::AutoWhite,
            kind: ToastKind::LowBattery,
            transport: Transport::Bluetooth,
            battery_percent: Some(15),
            battery_status: BatteryStatus::Discharging,
            led_rgb: [239, 68, 68],
            play_sound: false,
            sound_volume_percent: 100,
            scale_percent: 100,
        };
        let edge_svg = build_banner_svg(&edge_payload);
        assert!(edge_svg.contains("DualSense Edge 电量低"));
        assert!(edge_svg.contains("连接 USB 充电"));
        assert!(edge_svg.contains("15%"));
        assert!(edge_svg.contains("#f87171"));

        let std_payload = ToastPayload {
            is_edge: false,
            appearance: ControllerAppearance::AutoWhite,
            kind: ToastKind::LowBattery,
            transport: Transport::Bluetooth,
            battery_percent: Some(10),
            battery_status: BatteryStatus::Discharging,
            led_rgb: [239, 68, 68],
            play_sound: false,
            sound_volume_percent: 100,
            scale_percent: 100,
        };
        let std_svg = build_banner_svg(&std_payload);
        assert!(std_svg.contains("DualSense 电量低"));
        assert!(std_svg.contains("连接 USB 充电"));
        assert!(std_svg.contains("10%"));
        assert!(std_svg.contains("#f87171"));
    }

    #[test]
    fn animation_slides_in_left_holds_and_slides_out_right() {
        let (a0, x0) = animation_frame(0.0, 56.0);
        assert_eq!(a0, 0);
        assert_eq!(x0, 56);

        let (a_hold, x_hold) = animation_frame(ENTER_MS + 500.0, 56.0);
        assert_eq!(a_hold, 255);
        assert_eq!(x_hold, 0);

        let (a_end, x_end) = animation_frame(TOTAL_MS, 56.0);
        assert_eq!(a_end, 0);
        assert_eq!(x_end, 56);
    }

    #[test]
    fn scale_wav_pcm16_scales_notify_samples() {
        let full = scale_wav_pcm16(NOTIFY_WAV_BYTES, 100);
        assert_eq!(full, NOTIFY_WAV_BYTES);

        let half = scale_wav_pcm16(NOTIFY_WAV_BYTES, 50);
        assert_eq!(half.len(), NOTIFY_WAV_BYTES.len());
        // Header and LIST chunk before `data` (offset 78) must be untouched.
        assert_eq!(&half[..78], &NOTIFY_WAV_BYTES[..78]);

        let max_orig = NOTIFY_WAV_BYTES[78..]
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
            .max()
            .unwrap_or(0);
        let max_half = half[78..]
            .chunks_exact(2)
            .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
            .max()
            .unwrap_or(0);
        assert!(max_orig > 1000, "notify.wav should contain non-silent audio");
        let expected_half = ((max_orig as f32) * volume_percent_to_gain(50)).round() as i32;
        assert!(
            (max_half as i32 - expected_half).abs() <= 2,
            "50% peak {max_half} should match perceptual gain peak {expected_half}"
        );

        let muted = scale_wav_pcm16(NOTIFY_WAV_BYTES, 0);
        assert!(
            muted[78..].iter().all(|&b| b == 0),
            "0% volume should zero out all PCM samples"
        );
    }
}
