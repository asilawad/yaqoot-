//! Windows 8.1 build only: choose the WebView2 runtime before Tauri starts.
//!
//! The WebView2 109 runtime ships in `<install dir>\webview2-fixed-109` (installed as a
//! resource). Tauri's own `fixedRuntime` mode builds the folder path from a canonicalized
//! (`\\?\`-prefixed) exe path, which the loader may reject on Windows 8.1. Here we try several
//! spellings of the same folder with the loader itself and keep the first one it accepts,
//! falling back to an installed (Evergreen) runtime. Every launch writes a short report to
//! `webview2-startup.log` next to the exe; if nothing works, the report is shown in a message box.
//! This touches only process environment at startup — no application behaviour.

use std::fmt::Write as _;
use std::os::windows::ffi::OsStrExt;
use std::path::{Path, PathBuf};

use webview2_com_sys::Microsoft::Web::WebView2::Win32::GetAvailableCoreWebView2BrowserVersionString;
use windows::core::{PCWSTR, PWSTR};
use windows::Win32::Storage::FileSystem::GetShortPathNameW;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Registry::{RegGetValueW, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ};
use windows::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};

const FOLDER: &str = "webview2-fixed-109";
const ENV: &str = "WEBVIEW2_BROWSER_EXECUTABLE_FOLDER";

fn wide(s: &str) -> Vec<u16> {
    s.encode_utf16().chain(std::iter::once(0)).collect()
}

fn wide_path(p: &Path) -> Vec<u16> {
    p.as_os_str().encode_wide().chain(std::iter::once(0)).collect()
}

/// Ask the loader for the runtime version in `folder` (None = installed runtime).
fn probe(folder: Option<&Path>) -> Result<String, String> {
    let buf = folder.map(wide_path);
    let arg = buf.as_ref().map_or(PCWSTR::null(), |b| PCWSTR(b.as_ptr()));
    let mut ver = PWSTR::null();
    let res = unsafe { GetAvailableCoreWebView2BrowserVersionString(arg, &mut ver) };
    match res {
        Ok(()) if !ver.is_null() => {
            let s = unsafe { ver.to_string() }.unwrap_or_default();
            unsafe { CoTaskMemFree(Some(ver.0 as *const _)) };
            Ok(s)
        }
        Ok(()) => Err("no runtime (null version)".into()),
        Err(e) => Err(format!("HRESULT 0x{:08X}", e.code().0 as u32)),
    }
}

fn short_path(p: &Path) -> Option<PathBuf> {
    let w = wide_path(p);
    let mut out = vec![0u16; 1024];
    let n = unsafe { GetShortPathNameW(PCWSTR(w.as_ptr()), Some(&mut out)) } as usize;
    (n > 0 && n < out.len()).then(|| PathBuf::from(String::from_utf16_lossy(&out[..n])))
}

fn strip_verbatim(p: &Path) -> PathBuf {
    let s = p.to_string_lossy();
    match s.strip_prefix(r"\\?\") {
        Some(rest) if !rest.starts_with("UNC\\") => PathBuf::from(rest),
        _ => p.to_path_buf(),
    }
}

fn os_name() -> String {
    let get = |name: &str| -> String {
        let mut buf = vec![0u16; 256];
        let mut len = (buf.len() * 2) as u32;
        let key = wide(r"SOFTWARE\Microsoft\Windows NT\CurrentVersion");
        let val = wide(name);
        let r = unsafe {
            RegGetValueW(
                HKEY_LOCAL_MACHINE,
                PCWSTR(key.as_ptr()),
                PCWSTR(val.as_ptr()),
                RRF_RT_REG_SZ,
                None,
                Some(buf.as_mut_ptr() as *mut _),
                Some(&mut len),
            )
        };
        if r.is_ok() {
            let n = (len as usize / 2).saturating_sub(1);
            String::from_utf16_lossy(&buf[..n])
        } else {
            "?".into()
        }
    };
    format!("{} (build {})", get("ProductName"), get("CurrentBuild"))
}

pub fn select() {
    let mut log = String::new();
    let _ = writeln!(log, "Yaqoot WebView2 startup check");
    let _ = writeln!(log, "OS: {}", os_name());
    let _ = writeln!(log, "env {ENV} before: {:?}", std::env::var(ENV).ok());

    let exe = std::env::current_exe().unwrap_or_default();
    let exe_dir = exe.parent().map(Path::to_path_buf).unwrap_or_default();
    let plain_dir = strip_verbatim(&exe_dir);
    let plain = plain_dir.join(FOLDER);
    let _ = writeln!(log, "exe: {}", exe.display());
    for rel in ["msedgewebview2.exe", r"EBWebView\x64\EmbeddedBrowserWebView.dll", "msedge.dll"] {
        let _ = writeln!(log, "  exists {rel}: {}", plain.join(rel).exists());
    }

    let mut candidates: Vec<(&str, PathBuf)> = vec![("plain", plain.clone())];
    if let Some(s) = short_path(&plain) {
        candidates.push(("short 8.3", s));
    }
    if let Ok(c) = exe_dir.canonicalize() {
        candidates.push(("canonical", c.join(FOLDER)));
    }

    let mut chosen: Option<PathBuf> = None;
    for (name, path) in &candidates {
        let r = probe(Some(path));
        let _ = writeln!(log, "try {name} [{}]: {:?}", path.display(), r);
        if r.is_ok() && chosen.is_none() {
            chosen = Some(path.clone());
        }
    }

    match &chosen {
        Some(path) => {
            std::env::set_var(ENV, path);
            let _ = writeln!(log, "=> using bundled runtime: {}", path.display());
        }
        None => {
            std::env::remove_var(ENV);
            let r = probe(None);
            let _ = writeln!(log, "try installed runtime: {:?}", r);
            if r.is_ok() {
                let _ = writeln!(log, "=> using installed runtime");
            } else {
                let _ = writeln!(log, "=> NO WORKING WEBVIEW2 RUNTIME");
            }
        }
    }

    let log_path = exe_dir.join("webview2-startup.log");
    if std::fs::write(&log_path, &log).is_err() {
        let _ = std::fs::write(std::env::temp_dir().join("yaqoot-webview2-startup.log"), &log);
    }

    if chosen.is_none() && probe(None).is_err() {
        let text = wide(&format!(
            "WebView2 could not be started. Please send a photo of this message.\n\n{log}"
        ));
        let title = wide("Yaqoot Medical Clinic - WebView2 check");
        unsafe { MessageBoxW(None, PCWSTR(text.as_ptr()), PCWSTR(title.as_ptr()), MB_OK | MB_ICONERROR) };
    }
}
