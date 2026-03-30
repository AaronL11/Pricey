use tauri::Manager;
use tauri_plugin_shell::process::CommandEvent;
use tauri_plugin_shell::ShellExt;

// Helper function to wait for the Phoenix server to be ready
fn wait_for_server(url: &str, timeout_secs: u64) -> bool {
    let start = std::time::Instant::now();
    let timeout = std::time::Duration::from_secs(timeout_secs);

    while start.elapsed() < timeout {
        // ureq is synchronous, which is fine for a simple health check
        if let Ok(response) = ureq::get(url).call() {
            // Phoenix returns 200 or 302 (redirect to LiveView) when ready
            if response.status() == 200 || response.status() == 302 {
                return true;
            }
        }
        // Wait for a short period before retrying
        std::thread::sleep(std::time::Duration::from_millis(500));
    }
    false
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_shell::init())
        .setup(|app| {
            let app_handle = app.handle().clone();

            let app_support_dir = dirs::data_local_dir()
                .expect("Failed to get app support directory")
                .join("pricey");

            std::fs::create_dir_all(&app_support_dir)
                .expect("Failed to create app support directory");

            let database_path = app_support_dir.join("pricey.db");

            if cfg!(debug_assertions) {
                app.handle().plugin(
                    tauri_plugin_log::Builder::default()
                        .level(log::LevelFilter::Info)
                        .build(),
                )?;
                log::info!("Start Phoenix server separately.");
                return Ok(());
            }

            // --- Production Sidecar Launch Logic ---
            let database_path_str = database_path.to_str().unwrap().to_string();
            let fixed_port = "5000";

            // Spawn a new thread to manage the sidecar process
            std::thread::spawn(move || {
                let sidecar_command = app_handle.shell().command("pricey_launcher");

                // Set environment variables for the Phoenix release
                let (mut rx, _child) = sidecar_command
                    .env("DATABASE_PATH", database_path_str)
                    .env("PHX_SERVER", "true")
                    .env("PORT", fixed_port)
                    .spawn()
                    .expect("Failed to spawn process");

                let app_handle_nav = app_handle.clone();
                let port_nav = fixed_port.to_string();

                // Wait for the server to be ready
                let url = format!("http://localhost:{port_nav}");

                if wait_for_server(&url, 30) {
                    // 30 second timeout
                    if let Some(window) = app_handle_nav.get_webview_window("main") {
                        // Give the server a little extra time before navigating
                        std::thread::sleep(std::time::Duration::from_millis(500));
                        // Navigate the webview to the running Phoenix server
                        let _ = window.eval(&format!("window.location.replace('{}')", url));
                    }
                } else {
                    log::error!("Phoenix server failed to start within 30 seconds.");
                }

                // Log output from the Phoenix sidecar
                while let Some(event) = rx.blocking_recv() {
                    match event {
                        CommandEvent::Stdout(line) => {
                            log::info!("Phoenix: {}", String::from_utf8_lossy(&line));
                        }
                        CommandEvent::Stderr(line) => {
                            log::info!("Phoenix stderr: {}", String::from_utf8_lossy(&line));
                        }
                        CommandEvent::Error(err) => {
                            log::error!("Phoenix error: {}", err);
                        }
                        CommandEvent::Terminated(payload) => {
                            log::warn!("Phoenix terminated: {:?}", payload);
                            break;
                        }
                        _ => {}
                    }
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
