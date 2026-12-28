use tauri::webview::PageLoadEvent;

const INIT_SCRIPT: &str = r#"
(function() {
    if (window.__shkolaPushInit) return;
    window.__shkolaPushInit = true;

    const API_URL = "https://script.google.com/macros/s/AKfycbwNKf-VKZukYHuL-dRql6WfjFC-LeDcsHn-Px6P80m81YiJkP9MeWB_FycxIQO-n6Oj/exec";

    async function showNativePush(title, body) {
        try {
            if (window.__TAURI__?.notification) {
                let ok = await window.__TAURI__.notification.isPermissionGranted();
                if (!ok) {
                    const perm = await window.__TAURI__.notification.requestPermission();
                    ok = (perm === 'granted');
                }
                if (ok) {
                    window.__TAURI__.notification.sendNotification({ title, body });
                }
            }
        } catch (e) {}
    }

    function decodeTokenId(token) {
        try {
            if (typeof token !== 'string' || !token.includes('.')) return '';
            const b64 = token.split('.')[0].replace(/-/g, '+').replace(/_/g, '/');
            const json = JSON.parse(atob(b64));
            return json && json.id ? String(json.id).trim() : '';
        } catch (e) {
            return '';
        }
    }

    function getCurrentUser() {
        let login = window.__shkolaUserLogin || '';
        let id = window.__shkolaUserId || '';
        try {
            for (let i = 0; i < localStorage.length; i++) {
                const val = localStorage.getItem(localStorage.key(i)) || '';
                // 1. Декодируем ID напрямую из токена сессии
                const tid = decodeTokenId(val.replace(/^"|"$/g, ''));
                if (tid) id = tid;

                // 2. Проверяем JSON-объекты на наличие login и id
                if (val.startsWith('{')) {
                    const p = JSON.parse(val);
                    if (p.token) {
                        const fromToken = decodeTokenId(p.token);
                        if (fromToken) id = fromToken;
                    }
                    const u = p.currentUser || p.user || p;
                    if (u && typeof u === 'object') {
                        if (u.login) login = String(u.login).trim();
                        if (u.id) id = String(u.id).trim();
                    }
                }
            }
        } catch (e) {}
        return { login, id };
    }

    // Перехватываем ответы login и bootstrap, чтобы сразу сохранить login и id
    const origFetch = window.fetch;
    window.fetch = async function(...args) {
        const res = await origFetch.apply(this, args);
        try {
            const data = await res.clone().json();
            const u = data?.user || data?.currentUser;
            if (u) {
                if (u.login) window.__shkolaUserLogin = String(u.login).trim();
                if (u.id) window.__shkolaUserId = String(u.id).trim();
            }
        } catch (e) {}
        return res;
    };

    async function pollNotifications() {
        try {
            const res = await fetch(API_URL);
            const data = await res.json();
            if (!data || !Array.isArray(data.notifications)) return;

            const seen = JSON.parse(localStorage.getItem('shkola_seen_pushes') || '[]');
            const user = getCurrentUser();
            let changed = false;

            for (const item of data.notifications) {
                const id = String(item.id || '').trim();
                const target = String(item.target || '').trim();
                if (!id || seen.includes(id)) continue;

                const isForMe = target.toLowerCase() === 'all'
                    || (user.login && target === user.login)
                    || (user.id && target === user.id);

                if (isForMe) {
                    seen.push(id);
                    changed = true;
                    await showNativePush(item.title || 'Школа Онлайн', item.body || '');
                }
            }

            if (changed) {
                localStorage.setItem('shkola_seen_pushes', JSON.stringify(seen.slice(-200)));
            }
        } catch (e) {}
    }

    setTimeout(pollNotifications, 2000);
    setInterval(pollNotifications, 15000);
})();
"#;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .plugin(tauri_plugin_notification::init())
        .on_page_load(|window, payload| {
            if let PageLoadEvent::Finished = payload.event() {
                let _ = window.eval(INIT_SCRIPT);
            }
        })
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
