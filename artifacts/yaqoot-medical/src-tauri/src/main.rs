// Prevents an extra console/terminal window from appearing behind the app
// on Windows release builds — debug builds still show it for easier
// troubleshooting during development.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

// Windows 8.1 build: pick the bundled WebView2 109 runtime before Tauri starts.
#[cfg(windows)]
mod webview2_select;

fn main() {
    #[cfg(windows)]
    webview2_select::select();
    yaqoot_medical_lib::run();
}
