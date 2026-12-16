// macOS: окно через winit, пути ~/Library, один экземпляр через unix-сокет, диалоги через osascript.

use objc2_app_kit::{NSColor, NSView, NSWindowStyleMask, NSWindowTitleVisibility};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use slint::winit_030::WinitWindowAccessor;
use std::io::Read;
use std::os::unix::net::{UnixListener, UnixStream};
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::Mutex;

const APP_ID: &str = "yamusic-rs";
const LAUNCH_AGENT_LABEL: &str = "com.spolzermod.yamusic-rs";

pub fn created(w: &slint::Window) -> bool {
    w.with_winit_window(|_| ()).is_some()
}

pub fn is_visible(w: &slint::Window) -> bool {
    w.with_winit_window(|ww| ww.is_visible().unwrap_or(true)).unwrap_or(false)
}

// Нативное окно macOS: скруглённые углы, тень, прозрачный titlebar и системный светофор.
pub fn apply_window_style(w: &slint::Window, system_frame: bool, mini: bool) {
    w.with_winit_window(|ww| {
        let Ok(handle) = ww.window_handle() else { return };
        let RawWindowHandle::AppKit(appkit) = handle.as_raw() else { return };
        let view: &NSView = unsafe { &*(appkit.ns_view.as_ptr() as *const NSView) };
        let Some(ns_win) = view.window() else { return };
        if mini {
            ns_win.setStyleMask(NSWindowStyleMask::Borderless);
            ns_win.setOpaque(false);
            ns_win.setBackgroundColor(Some(&NSColor::clearColor()));
            ns_win.setHasShadow(true);
            view.setWantsLayer(true);
            if let Some(layer) = view.layer() {
                layer.setCornerRadius(14.0);
                layer.setMasksToBounds(true);
            }
        } else if system_frame {
            ns_win.setOpaque(true);
            if let Some(layer) = view.layer() {
                layer.setCornerRadius(0.0);
            }
            ns_win.setStyleMask(
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable,
            );
            ns_win.setTitlebarAppearsTransparent(false);
            ns_win.setTitleVisibility(NSWindowTitleVisibility::Visible);
            ns_win.setHasShadow(true);
        } else {
            ns_win.setOpaque(true);
            if let Some(layer) = view.layer() {
                layer.setCornerRadius(0.0);
            }
            ns_win.setStyleMask(
                NSWindowStyleMask::Titled
                    | NSWindowStyleMask::Closable
                    | NSWindowStyleMask::Miniaturizable
                    | NSWindowStyleMask::Resizable
                    | NSWindowStyleMask::FullSizeContentView,
            );
            ns_win.setTitlebarAppearsTransparent(true);
            ns_win.setTitleVisibility(NSWindowTitleVisibility::Hidden);
            ns_win.setHasShadow(true);
        }
    });
}

pub fn prepare(w: &slint::Window) {
    apply_window_style(w, false, false);
}

pub fn minimize(w: &slint::Window) {
    w.set_minimized(true);
}

pub fn raise(w: &slint::Window) {
    w.set_minimized(false);
    w.with_winit_window(|w| {
        w.set_visible(true);
        w.focus_window();
    });
    if let Some(mtm) = objc2::MainThreadMarker::new() {
        let app = objc2_app_kit::NSApplication::sharedApplication(mtm);
        #[allow(deprecated)]
        app.activateIgnoringOtherApps(true);
    }
}

pub fn scale(w: &slint::Window) -> f32 {
    w.with_winit_window(|w| w.scale_factor() as f32).unwrap_or(1.0)
}

pub fn wheel_px(_horizontal: bool) -> Option<f32> {
    None
}

pub fn work_area(w: &slint::Window) -> (i32, i32, i32, i32) {
    w.with_winit_window(|w| {
        let m = w.current_monitor()?;
        let (p, s) = (m.position(), m.size());
        Some((p.x, p.y, p.x + s.width as i32, p.y + s.height as i32))
    })
    .flatten()
    .unwrap_or_else(|| {
        let s = w.size();
        (0, 0, s.width as i32, s.height as i32)
    })
}

// Нативные диалоги через osascript
fn applescript(script: &str) -> Option<String> {
    let out = Command::new("/usr/bin/osascript")
        .args(["-e", script])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    let text = String::from_utf8_lossy(&out.stdout).trim_end_matches(&['\r', '\n'][..]).to_string();
    (!text.is_empty()).then_some(text)
}

fn escape_as(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"")
}

pub fn pick_image(_: &slint::Window, title: &str) -> Option<String> {
    let script = format!(
        r#"POSIX path of (choose file with prompt "{}" of type {{"public.jpeg", "public.png"}})"#,
        escape_as(title)
    );
    applescript(&script)
}

pub fn pick_audio(_: &slint::Window, title: &str) -> Vec<String> {
    let script = format!(
        r#"set picked to choose file with prompt "{}" of type {{"public.mp3", "org.xiph.flac", "com.microsoft.waveform-audio", "public.mpeg-4-audio", "public.aac-audio", "org.xiph.ogg", "org.xiph.opus", "com.microsoft.windows-media-wma"}} with multiple selections allowed
set out to ""
repeat with f in picked
    set out to out & (POSIX path of f) & linefeed
end repeat
return out"#,
        escape_as(title)
    );
    applescript(&script)
        .map(|list| list.lines().filter(|l| !l.is_empty()).map(String::from).collect())
        .unwrap_or_default()
}

pub fn pick_folder(_: &slint::Window, title: &str, start: &str) -> Option<String> {
    let default_loc = if !start.is_empty() && std::path::Path::new(start).exists() {
        format!(r#" default location (POSIX file "{}")"#, escape_as(start))
    } else {
        String::new()
    };
    let script = format!(
        r#"POSIX path of (choose folder with prompt "{}"{})"#,
        escape_as(title),
        default_loc
    );
    applescript(&script)
}

pub fn open_url(url: &str) {
    if let Ok(mut child) = Command::new("/usr/bin/open")
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        std::thread::spawn(move || child.wait());
    }
}

pub fn reveal_file(path: &str) {
    if let Ok(mut child) = Command::new("/usr/bin/open")
        .args(["-R", path])
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        std::thread::spawn(move || child.wait());
    }
}

#[allow(dead_code)]
pub fn trim_memory() {}

pub fn release_memory() {}

// Тёмная тема: defaults read -g AppleInterfaceStyle возвращает "Dark"
pub fn system_light_theme() -> bool {
    let out = Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleInterfaceStyle"])
        .stderr(Stdio::null())
        .output();
    !matches!(out, Ok(o) if o.status.success() && String::from_utf8_lossy(&o.stdout).trim().eq_ignore_ascii_case("Dark"))
}

pub fn preferred_languages() -> Vec<String> {
    let mut out = Vec::new();
    if let Ok(res) = Command::new("/usr/bin/defaults")
        .args(["read", "-g", "AppleLanguages"])
        .stderr(Stdio::null())
        .output()
    {
        if res.status.success() {
            let text = String::from_utf8_lossy(&res.stdout);
            for line in text.lines() {
                let item = line.trim().trim_end_matches(',').trim_matches('"').trim();
                if !item.is_empty() && item != "(" && item != ")" {
                    out.push(item.to_string());
                }
            }
        }
    }
    if out.is_empty() {
        let locale = ["LC_ALL", "LC_MESSAGES", "LANG"]
            .iter()
            .filter_map(|v| std::env::var(v).ok())
            .find(|v| !v.is_empty());
        if let Some(v) = locale.filter(|v| v != "C" && v != "POSIX") {
            out.push(v);
        }
    }
    out
}

fn home() -> PathBuf {
    PathBuf::from(std::env::var("HOME").unwrap_or_else(|_| ".".into()))
}

pub fn config_base() -> PathBuf {
    home().join("Library").join("Application Support")
}

pub fn cache_base() -> PathBuf {
    home().join("Library").join("Caches")
}

pub fn music_dir() -> PathBuf {
    home().join("Music")
}

pub fn hostname() -> Option<String> {
    let out = Command::new("/usr/sbin/scutil")
        .args(["--get", "ComputerName"])
        .stderr(Stdio::null())
        .output()
        .ok()?;
    if out.status.success() {
        let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
        if !name.is_empty() {
            return Some(name);
        }
    }
    let out = Command::new("/bin/hostname").arg("-s").stderr(Stdio::null()).output().ok()?;
    let name = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!name.is_empty()).then_some(name)
}

// Буфер обмена через arboard
thread_local! {
    static CLIPBOARD: std::cell::RefCell<Option<arboard::Clipboard>> = const { std::cell::RefCell::new(None) };
}

pub fn copy_text(text: &str) {
    CLIPBOARD.with(|c| {
        let mut c = c.borrow_mut();
        if c.is_none() {
            *c = arboard::Clipboard::new().ok();
        }
        if let Some(c) = c.as_mut() {
            let _ = c.set_text(text);
        }
    });
}

pub fn copy_image(width: u32, height: u32, rgba: &[u8]) {
    CLIPBOARD.with(|c| {
        let mut c = c.borrow_mut();
        if c.is_none() {
            *c = arboard::Clipboard::new().ok();
        }
        if let Some(c) = c.as_mut() {
            let image = arboard::ImageData {
                width: width as usize,
                height: height as usize,
                bytes: rgba.into(),
            };
            let _ = c.set_image(image);
        }
    });
}

// Автозапуск через LaunchAgent
fn autostart_file() -> PathBuf {
    home().join("Library").join("LaunchAgents").join(format!("{LAUNCH_AGENT_LABEL}.plist"))
}

pub fn autostart_enabled() -> bool {
    autostart_file().exists()
}

pub fn set_autostart(on: bool) -> bool {
    let file = autostart_file();
    if !on {
        return std::fs::remove_file(&file).is_ok() || !file.exists();
    }
    let Some(exe) = std::env::current_exe().ok() else { return false };
    let exe_str = exe
        .to_string_lossy()
        .replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;");
    let plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>Label</key>
    <string>{LAUNCH_AGENT_LABEL}</string>
    <key>ProgramArguments</key>
    <array>
        <string>{exe_str}</string>
    </array>
    <key>RunAtLoad</key>
    <true/>
</dict>
</plist>
"#
    );
    file.parent().is_some_and(|d| std::fs::create_dir_all(d).is_ok()) && std::fs::write(&file, plist).is_ok()
}

pub fn refresh_autostart() {
    if autostart_enabled() {
        set_autostart(true);
    }
}

// Единственный экземпляр через unix-сокет
fn socket_path() -> PathBuf {
    std::env::temp_dir().join(format!("{APP_ID}.sock"))
}

static LISTENER: Mutex<Option<UnixListener>> = Mutex::new(None);

pub fn claim_instance() -> bool {
    let path = socket_path();
    let listener = match UnixListener::bind(&path) {
        Ok(l) => l,
        Err(e) if e.kind() == std::io::ErrorKind::AddrInUse => {
            if UnixStream::connect(&path).is_ok() {
                return false;
            }
            let _ = std::fs::remove_file(&path);
            match UnixListener::bind(&path) {
                Ok(l) => l,
                Err(_) => return true,
            }
        }
        Err(_) => return true,
    };
    *LISTENER.lock().unwrap() = Some(listener);
    true
}

pub fn wake_existing() {
    use std::io::Write;
    if let Ok(mut s) = UnixStream::connect(socket_path()) {
        let _ = s.write_all(b"show");
    }
}

pub fn on_wake(f: impl Fn() + Send + 'static) {
    let Some(listener) = LISTENER.lock().unwrap().take() else { return };
    std::thread::spawn(move || {
        for mut s in listener.incoming().flatten() {
            let mut buf = [0u8; 4];
            if s.read(&mut buf).is_ok_and(|n| n > 0) {
                f();
            }
        }
    });
}

pub fn cleanup() {
    let _ = std::fs::remove_file(socket_path());
}
