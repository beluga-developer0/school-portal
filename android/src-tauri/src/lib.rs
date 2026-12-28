use serde::Deserialize;
use std::collections::HashSet;
use std::fs;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tauri::webview::PageLoadEvent;
use tauri::{Manager, State};
use tauri_plugin_notification::NotificationExt;

#[derive(Default)]
struct ActiveUser {
    login: String,
    id: String,
}

struct AppState {
    user: Arc<Mutex<ActiveUser>>,
}

#[derive(Deserialize)]
struct ApiResponse {
    notifications: Option<Vec<PushItem>>,
}

#[derive(Deserialize)]
struct PushItem {
    id: String,
    target: String,
    title: String,
    body: String,
}

#[tauri::command]
fn set_active_user(state: State<'_, AppState>, login: String, id: String) {
    if let Ok(mut u) = state.user.lock() {
        u.login = login.trim().to_string();
        u.id = id.trim().to_string();
    }
}

const INIT_SCRIPT: &str = r#"
(function() {
    if (window.__shkolaHooked) return;
    window.__shkolaHooked = true;

    function syncUser(u) {
        if (!u || typeof u !== 'object') return;
        const login = String(u.login || '');
        const id = String(u.id || '');
        if ((login || id) && window.__TAURI__?.core?.invoke) {
            window.__TAURI__.core.invoke('set_active_user', { login, id }).catch(() => {});
        }
    }

    function scanStorage() {
        try {
            for (let i = 0; i < localStorage.length; i++) {
                const val = localStorage.getItem(localStorage.key(i));
                if (val && val.startsWith('{')) {
                    const parsed = JSON.parse(val);
                    if (parsed.login || parsed.id) syncUser(parsed);
                    if (parsed.user) syncUser(parsed.user);
                    if (parsed.currentUser) syncUser(parsed.currentUser);
                }
            }
        } catch (e) {}
    }

    scanStorage();
    setInterval(scanStorage, 3000);

    const origFetch = window.fetch;
    window.fetch = async function(...args) {
        const res = await origFetch.apply(this, args);
        try {
            const data = await res.clone().json();
            if (data && data.user) syncUser(data.user);
            if (data && data.currentUser) syncUser(data.currentUser);
        } catch (e) {}
        return res;
    };
})();
"#;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    let active_user = Arc::new(Mutex::new(ActiveUser::default()));
    let bg_user = active_user.clone();

    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .manage(AppState { user: active_user })
        .invoke_handler(tauri::generate_handler![set_active_user])
        .on_page_load(|window, payload| {
            if let PageLoadEvent::Finished = payload.event() {
                let _ = window.eval(INIT_SCRIPT);
            }
        })
        .setup(move |app| {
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

                let client = reqwest::Client::builder()
                    .user_agent("Mozilla/5.0 (Linux; Android 14) AppleWebKit/537.36")
                    .build()
                    .unwrap_or_else(|_| reqwest::Client::new());

                let url = "https://script.google.com/macros/s/AKfycbwNKf-VKZukYHuL-dRql6WfjFC-LeDcsHn-Px6P80m81YiJkP9MeWB_FycxIQO-n6Oj/exec";

                loop {
                    let (cur_login, cur_id) = bg_user
                        .lock()
                        .map(|u| (u.login.clone(), u.id.clone()))
                        .unwrap_or_default();

                    if let Ok(resp) = client.get(url).send().await {
                        if let Ok(data) = resp.json::<ApiResponse>().await {
                            if let Some(list) = data.notifications {
                                let mut updated = false;
                                for item in list {
                                    let id = item.id.trim().to_string();
                                    let target = item.target.trim();
                                    if id.is_empty() || seen.contains(&id) {
                                        continue;
                                    }

                                    let is_for_me = target.eq_ignore_ascii_case("all")
                                        || (!cur_login.is_empty() && target == cur_login)
                                        || (!cur_id.is_empty() && target == cur_id);

                                    if is_for_me {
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
                    tokio::time::sleep(Duration::from_secs(10)).await;
                }
            });
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
