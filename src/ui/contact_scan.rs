//! Local QR reader using zbarimg; on Linux, a single webcam frame via FFmpeg.
use std::{path::Path, process::{Command, Stdio}, sync::mpsc::{self, Receiver}};
use eframe::egui::Context;

pub type Scan = Receiver<Result<String, String>>;
fn decode(path: &Path) -> Result<String, String> {
    let out = Command::new("zbarimg").args(["--quiet", "--raw", "-Sdisable", "-Sqrcode.enable", "--"]).arg(path)
        .stdin(Stdio::null()).output().map_err(|_| "Install zbarimg (Debian: sudo apt install zbar-tools); then retry.".to_string())?;
    if !out.status.success() { return Err("No QR code found in image.".into()); }
    let text = String::from_utf8(out.stdout).map_err(|_| "QR is not UTF-8.".to_string())?;
    let mut lines = text.lines();
    let first = lines.next().ok_or("Empty QR code.")?;
    if lines.next().is_some() || first.len() > 8192 { return Err("Expected one YggChat contact QR.".into()); }
    Ok(first.to_string())
}

pub fn pick(ctx: &Context, camera: bool) -> Scan {
    let (tx, rx) = mpsc::channel();
    let ctx = ctx.clone();
    std::thread::spawn(move || {
        let result = if camera { capture() } else {
            let Some(path) = crate::platform::file_dialog().add_filter("QR image", &["png", "jpg", "jpeg", "bmp", "webp"]).pick_file() else {
                ctx.request_repaint(); return;
            };
            decode(&path)
        };
        let _ = tx.send(result);
        ctx.request_repaint();
    });
    rx
}

#[cfg(target_os = "linux")]
fn capture() -> Result<String, String> {
    use std::{fs, sync::atomic::{AtomicU64, Ordering}};
    static COUNTER: AtomicU64 = AtomicU64::new(0);
    let ffmpeg = crate::media::ffmpeg::locate().ok_or("Install FFmpeg first.")?;
    let device = std::env::var("MIMIR_QR_CAMERA").unwrap_or_else(|_| "/dev/video0".into());
    if !device.starts_with("/dev/video") { return Err("Invalid video device.".into()); }
    let dir = std::env::temp_dir().join(format!("mimir-qr-{}-{}", std::process::id(), COUNTER.fetch_add(1, Ordering::Relaxed)));
    use std::os::unix::fs::DirBuilderExt;
    fs::DirBuilder::new().mode(0o700).create(&dir).map_err(|e| e.to_string())?;
    let path = dir.join("frame.png");
    let result = (|| {
        let status = Command::new("timeout").args(["-k", "2s", "12s"]).arg(ffmpeg)
            .args(["-nostdin", "-hide_banner", "-loglevel", "error", "-f", "v4l2", "-i", &device, "-frames:v", "1"])
            .arg(&path).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null()).status().map_err(|e| e.to_string())?;
        if !status.success() { return Err("Camera capture failed; check device and permissions.".into()); }
        decode(&path)
    })();
    let _ = fs::remove_file(&path); let _ = fs::remove_dir(&dir);
    result
}
#[cfg(not(target_os = "linux"))]
fn capture() -> Result<String, String> { Err("Camera capture is currently Linux-only; use an image file.".into()) }
