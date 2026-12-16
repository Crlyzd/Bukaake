/**
 * Bukaake Capture & Recording IPC Commands
 * Handles GDI screen capture, low-RAM chunk streaming, folder picking, and Alitken launch (< 180 lines)
 */

use crate::capture::screen_capture::{self, ScreenCapturePayload};
use crate::capture::native_recorder;
use crate::capture::ebml_patcher;
use crate::platform::process_memory;
use std::fs::{self, OpenOptions};
use std::io::Write;
use std::path::{Path, PathBuf};
use tauri::Manager;

#[tauri::command]
pub fn capture_screen() -> Result<ScreenCapturePayload, String> {
    screen_capture::capture_desktop()
}

#[tauri::command]
pub fn get_default_videos_dir(app: tauri::AppHandle) -> Result<String, String> {
    let candidates: [Option<PathBuf>; 4] = [
        app.path().video_dir().ok().map(|p| p.join("Captures")),
        std::env::var("USERPROFILE")
            .ok()
            .filter(|p| !p.is_empty())
            .map(|p| PathBuf::from(p).join("Videos").join("Captures")),
        app.path().home_dir().ok().map(|p| p.join("Videos").join("Captures")),
        Some(std::env::temp_dir().join("Bukaake").join("Captures")),
    ];
    for candidate in candidates.into_iter().flatten() {
        if fs::create_dir_all(&candidate).is_ok() {
            return Ok(crate::imaging::neighbor_scanner::clean_windows_path(&candidate));
        }
    }
    Err("Failed to resolve or create default capture directory".to_string())
}

#[tauri::command]
pub fn ensure_and_open_dir(path: String) -> Result<(), String> {
    let clean = crate::imaging::neighbor_scanner::clean_windows_path(Path::new(&path));
    if clean.is_empty() {
        return Err("Empty directory path".to_string());
    }
    fs::create_dir_all(&clean).map_err(|e| format!("Failed to create directory: {}", e))?;
    crate::platform::file_ops::reveal_in_folder(&clean)
}

#[tauri::command]
pub fn start_native_recording(
    region: Option<native_recorder::CaptureRegion>,
    fps: Option<u32>,
    bitrate: Option<u32>,
    record_sys: Option<bool>,
    record_mic: Option<bool>,
    sync_offset_ms: Option<i32>,
    show_click_effects: Option<bool>,
    sound_click_effects: Option<bool>,
    click_volume: Option<f32>,
    record_cursor: Option<bool>,
) -> Result<String, String> {
    let temp_dir = std::env::temp_dir().join("Bukaake").join("captures");
    let _ = fs::create_dir_all(&temp_dir);
    let ms = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_millis()).unwrap_or(0);
    let temp_file = temp_dir.join(format!("rec_{}.mp4", ms));
    native_recorder::start_native_recording(
        temp_file,
        region,
        fps.unwrap_or(60),
        bitrate.unwrap_or(6_000_000),
        record_sys.unwrap_or(true),
        record_mic.unwrap_or(false),
        sync_offset_ms,
        show_click_effects.unwrap_or(true),
        sound_click_effects.unwrap_or(true),
        click_volume,
        record_cursor.unwrap_or(true),
    )
}

#[tauri::command]
pub fn pause_native_recording() -> Result<(), String> {
    native_recorder::pause_native_recording()
}

#[tauri::command]
pub fn resume_native_recording() -> Result<(), String> {
    native_recorder::resume_native_recording()
}

#[tauri::command]
pub fn stop_native_recording() -> Result<native_recorder::NativeRecordingResult, String> {
    native_recorder::stop_native_recording()
}

#[tauri::command]
pub fn discard_native_recording(temp_path: Option<String>) -> Result<(), String> {
    let _ = native_recorder::discard_native_recording();
    if let Some(tp) = temp_path {
        let p = Path::new(&tp);
        if p.exists() {
            let _ = fs::remove_file(p);
        }
    }
    process_memory::trim_process_tree();
    Ok(())
}

#[tauri::command]
pub fn init_recording_stream(temp_filename: String) -> Result<String, String> {
    let p = std::env::temp_dir().join("Bukaake").join("captures").join(temp_filename);
    if let Some(parent) = p.parent() { let _ = fs::create_dir_all(parent); }
    let _ = fs::File::create(&p).map_err(|e| e.to_string())?;
    Ok(p.to_string_lossy().to_string())
}

#[tauri::command]
pub fn append_recording_chunk(temp_path: String, chunk: Vec<u8>) -> Result<(), String> {
    let mut file = OpenOptions::new().create(true).append(true).open(&temp_path).map_err(|e| e.to_string())?;
    file.write_all(&chunk).map_err(|e| e.to_string())
}

#[tauri::command]
pub fn finalize_recording(temp_path: String, dest_path: String, duration_ms: Option<f64>) -> Result<String, String> {
    process_memory::set_recording_memory_lockout(false);
    let temp = Path::new(&temp_path);
    let dest = Path::new(&dest_path);
    if let Some(parent) = dest.parent() { let _ = fs::create_dir_all(parent); }

    if temp_path.ends_with(".webm") {
        if let Some(ms) = duration_ms {
            let _ = ebml_patcher::patch_webm_duration(temp, dest, ms);
        } else if let Err(_) = fs::rename(temp, dest) {
            fs::copy(temp, dest).map_err(|e| format!("Failed to copy recording: {}", e))?;
            let _ = fs::remove_file(temp);
        }
    } else if let Err(_) = fs::rename(temp, dest) {
        fs::copy(temp, dest).map_err(|e| format!("Failed to copy recording: {}", e))?;
        let _ = fs::remove_file(temp);
    }
    process_memory::trim_process_tree();
    Ok(dest.to_string_lossy().to_string())
}

#[tauri::command]
pub fn discard_recording(temp_path: String) -> Result<(), String> {
    discard_native_recording(Some(temp_path))
}

#[tauri::command]
pub fn prompt_save_recording(default_name: String, default_dir: Option<String>) -> Result<Option<String>, String> {
    let mut dialog = rfd::FileDialog::new()
        .set_file_name(&default_name)
        .add_filter("MP4 Video", &["mp4"])
        .add_filter("WebM Video", &["webm"]);
    if let Some(dir) = default_dir {
        let p = PathBuf::from(dir);
        if p.is_dir() { dialog = dialog.set_directory(p); }
    }
    Ok(dialog.save_file().map(|p| p.to_string_lossy().to_string()))
}

pub use super::external_launch::{launch_alitken, prompt_select_executable, prompt_select_folder};

#[tauri::command]
pub fn prepare_screen_snip(app: tauri::AppHandle) -> Result<ScreenCapturePayload, String> {
    crate::platform::reclaim::set_snip_active(true);

    let mut scale_factor = 1.0;
    if let Some(win) = app.get_webview_window("main") {
        if let Ok(Some(m)) = win.current_monitor() {
            scale_factor = m.scale_factor();
        }
    }

    match screen_capture::capture_desktop() {
        Ok(mut payload) => {
            payload.scale_factor = scale_factor;
            Ok(payload)
        }
        Err(e) => {
            crate::platform::reclaim::set_snip_active(false);
            Err(e)
        }
    }
}

#[tauri::command]
pub fn show_screen_snip(app: tauri::AppHandle) -> Result<(), String> {
    if let Some(s) = app.get_webview_window("snipper") {
        if let Ok(Some(m)) = s.current_monitor() {
            let _ = s.set_position(tauri::Position::Physical(*m.position()));
            let _ = s.set_size(tauri::Size::Physical(*m.size()));
        }
        let _ = s.unminimize();
        let _ = s.set_resizable(false);
        let _ = s.set_ignore_cursor_events(false);
        let _ = s.set_always_on_top(true);
        let _ = s.show();
        let _ = s.set_focus();
    }
    Ok(())
}

#[tauri::command]
pub fn finish_screen_snip(
    app: tauri::AppHandle,
    open_main: Option<bool>,
    was_fullscreen: Option<bool>,
    was_minimized: Option<bool>,
    was_hidden: Option<bool>,
) -> Result<(), String> {
    let _ = (was_fullscreen, was_minimized, was_hidden);
    if let Some(snipper) = app.get_webview_window("snipper") {
        let _ = snipper.set_always_on_top(false);
        let _ = snipper.hide();
    }

    crate::platform::reclaim::set_snip_active(false);

    if open_main.unwrap_or(false) {
        crate::platform::reclaim::cancel_reclaim();
        if let Some(win) = app.get_webview_window("main") {
            let is_visible = win.is_visible().unwrap_or(false);
            if !is_visible {
                let _ = win.set_fullscreen(false);
                let _ = win.set_size(tauri::Size::Logical(tauri::LogicalSize { width: 680.0, height: 480.0 }));
                #[cfg(target_os = "windows")]
                {
                    let tint = Some((16, 19, 28, 248));
                    let _ = window_vibrancy::apply_acrylic(&win, tint);
                }
            }
            let _ = win.unminimize();
            let _ = win.show();
            crate::platform::window_transition::set_cloak(&win, false);
            let _ = win.set_focus();
            #[cfg(target_os = "windows")]
            if let Ok(hwnd) = win.hwnd() {
                use windows::Win32::UI::WindowsAndMessaging::{BringWindowToTop, SetForegroundWindow};
                unsafe {
                    let _ = BringWindowToTop(windows::Win32::Foundation::HWND(hwnd.0));
                    let _ = SetForegroundWindow(windows::Win32::Foundation::HWND(hwnd.0));
                }
            }
        }
    } else {
        crate::platform::reclaim::request_idle_reclaim(&app, "snip");
    }
    Ok(())
}

#[tauri::command]
pub fn save_screenshot_to_dir(
    base64_png: String,
    dest_dir: String,
    filename: String,
) -> Result<String, String> {
    use base64::Engine;
    let clean_b64 = if let Some(idx) = base64_png.find(',') {
        &base64_png[idx + 1..]
    } else {
        &base64_png
    };
    let bytes = base64::engine::general_purpose::STANDARD
        .decode(clean_b64)
        .map_err(|e| format!("Base64 decode error: {}", e))?;

    let dest = Path::new(&dest_dir);
    fs::create_dir_all(dest).map_err(|e| format!("Failed to create folder: {}", e))?;
    let target = dest.join(&filename);
    fs::write(&target, bytes).map_err(|e| format!("Failed to write screenshot file: {}", e))?;

    Ok(target.to_string_lossy().to_string())
}

