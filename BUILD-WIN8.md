# Yaqoot Medical Clinic — Windows 8.1 build

Local-only repo (no remote). Same app code as the main repo; only build/toolchain config differs.

Target machine: Windows Embedded 8.1 Industry Pro, x64, Core i3 M350, 2 GB RAM.

## What differs from the main build
| Area | Main repo | This repo |
|---|---|---|
| Rust | latest stable | 1.77.2 (`src-tauri/rust-toolchain.toml`) — last version whose binaries run on Windows 7/8.x |
| Cargo.lock | latest crates | regenerated with `rust-version = "1.77.2"` + MSRV-aware resolver |
| C runtime | dynamic | static (`+crt-static`, `src-tauri/.cargo/config.toml`) |
| WebView2 | `offlineInstaller` (latest, refuses Win 8.1) | `fixedRuntime` 109.0.1518.140 bundled in the app |
| Installer | NSIS + MSI | NSIS |
| Frontend | default targets | `chrome109`, Lightning CSS (oklch → hex fallbacks) |

## Build
```powershell
powershell -ExecutionPolicy Bypass -File scripts\fetch-webview2-109.ps1   # once
pnpm install
cd artifacts\yaqoot-medical
pnpm run tauri:build:win8   # sets STATIC_VCRUNTIME=false -> fully static C runtime
```
Output: `artifacts\yaqoot-medical\src-tauri\target\release\bundle\nsis\Yaqoot Medical Clinic_<ver>_x64-setup.exe`

## Porting future app changes
Copy changed files under `artifacts/yaqoot-medical/src` (and `src-tauri/src`, `migrations`) from the main repo, then rebuild. Do not copy `Cargo.lock`, `tauri.conf.json`, `vite.config.ts` or `.cargo/`.
