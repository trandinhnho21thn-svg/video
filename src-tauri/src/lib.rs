use serde::Serialize;
use std::{path::Path, process::Command};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct MediaInfo { path: String, name: String, duration: f64 }

#[tauri::command]
fn probe_media(path: String) -> Result<MediaInfo, String> {
    let input = Path::new(&path);
    if !input.is_file() { return Err("Không tìm thấy tệp video đã chọn.".into()); }
    let output = Command::new("ffprobe").args(["-v", "error", "-show_entries", "format=duration", "-of", "default=noprint_wrappers=1:nokey=1"]).arg(&path).output().map_err(|e| format!("Không thể chạy ffprobe. Hãy cài FFmpeg: {e}"))?;
    if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).trim().to_string()); }
    let duration = String::from_utf8_lossy(&output.stdout).trim().parse::<f64>().map_err(|_| "Không đọc được thời lượng video.".to_string())?;
    if !duration.is_finite() || duration <= 0.0 { return Err("Video không có thời lượng hợp lệ.".into()); }
    Ok(MediaInfo { path, name: input.file_name().and_then(|n| n.to_str()).unwrap_or("video").to_string(), duration })
}

#[tauri::command]
fn export_clip(input_path: String, output_path: String, start_seconds: f64, end_seconds: f64) -> Result<String, String> {
    if !start_seconds.is_finite() || !end_seconds.is_finite() || start_seconds < 0.0 || end_seconds <= start_seconds { return Err("Khoảng cắt video không hợp lệ.".into()); }
    if !Path::new(&input_path).is_file() { return Err("Không tìm thấy tệp video nguồn.".into()); }
    if output_path.trim().is_empty() { return Err("Đường dẫn xuất video không hợp lệ.".into()); }
    let duration = end_seconds - start_seconds;
    let output = Command::new("ffmpeg").args(["-hide_banner", "-y", "-ss"]).arg(format!("{start_seconds:.3}")).arg("-i").arg(&input_path).arg("-t").arg(format!("{duration:.3}")).args(["-map", "0:v:0", "-map", "0:a?", "-c:v", "libx264", "-preset", "veryfast", "-crf", "20", "-c:a", "aac", "-movflags", "+faststart"]).arg(&output_path).output().map_err(|e| format!("Không thể chạy FFmpeg. Hãy cài FFmpeg: {e}"))?;
    if !output.status.success() { return Err(String::from_utf8_lossy(&output.stderr).trim().to_string()); }
    Ok(format!("Đã xuất video: {output_path}"))
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default().plugin(tauri_plugin_dialog::init()).invoke_handler(tauri::generate_handler![probe_media, export_clip]).run(tauri::generate_context!()).expect("error while running Framecut");
}
