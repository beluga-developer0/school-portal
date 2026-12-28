use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::time::Duration;
use tauri::Manager;
use tauri_plugin_notification::NotificationExt;

#[derive(Deserialize)]
struct ApiResponse {
    notifications: Option<Vec<PushItem>>,
}

#[derive(Deserialize)]
struct PushItem {
    id: String,
    #[allow(dead_code)]
    target: String,
    title: String,
    body: String,
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .setup(|app| {
            let handle = app.handle().clone();
            tauri::async_runtime::spawn(async move {
                let _ = handle.notification().request_permission();

                let state_file = handle
                    .path()
                    .app_data_dir()
                    .unwrap_or_else(|_| std::env::temp_dir())
                    .join("seen_pushes.json");

                if let Some(parent) = state_file.parent() {
                    let _ = fs::create_dir_all(parent);
                }

                let mut seen: HashSet<String> = fs::read_to_string(&state_file)
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or_default();

                let client = reqwest::Client::new();
                let url = "https://script.google.com/macros/s/AKfycbwNKf-VKZukYHuL-dRql6WfjFC-LeDcsHn-Px6P80m81YiJkP9MeWB_FycxIQO-n6Oj/exec";

                loop {
                    if let Ok(resp) = client.get(url).send().await {
                        if let Ok(data) = resp.json::<ApiResponse>().await {
                            if let Some(list) = data.notifications {
                                let mut updated = false;
                                for item in list {
                                    let id = item.id.trim().to_string();
                                    if !id.is_empty() && !seen.contains(&id) {
                                        seen.insert(id);
                                        updated = true;
                                        let _ = handle
                                            .notification()
                                            .builder()
                                            .title(&item.title)
                                            .body(&item.body)
                                            .show();
                                    }
                                }
                                if updated {
                                    if let Ok(json) = serde_json::to_string(&seen) {
                                        let _ = fs::write(&state_file, json);
                                    }
                                }
                            }
                        }
                    }
                    tokio::time::sleep(Duration::from_secs(30)).await;
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
