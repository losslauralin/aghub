// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

fn main() {
	// On NVIDIA proprietary drivers under Wayland, WebKitGTK's DMA-BUF
	// renderer can crash when it negotiates the `linux-drm-syncobj-v1`
	// explicit-sync protocol with the driver. Setting this before Tauri
	// initializes the webview makes NVIDIA fall back to implicit sync while
	// keeping hardware acceleration enabled. It covers every launch path
	// (app icon, terminal, autostart) since they all run this binary, so a
	// bare `aghub` from the terminal no longer needs a manual env prefix.
	// Only set when unset, so a user can explicitly opt out with `=0`. This
	// intentionally does NOT set GDK_BACKEND=x11 or
	// WEBKIT_DISABLE_DMABUF_RENDERER=1 (both unreliable on NVIDIA).
	#[cfg(target_os = "linux")]
	if std::env::var_os("__NV_DISABLE_EXPLICIT_SYNC").is_none() {
		std::env::set_var("__NV_DISABLE_EXPLICIT_SYNC", "1");
	}

	aghub_desktop_lib::run()
}
