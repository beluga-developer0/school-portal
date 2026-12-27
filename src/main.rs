#![windows_subsystem = "windows"]

#[cfg(target_os = "windows")]
mod win_gui {
    #![allow(static_mut_refs)]

    use std::ffi::c_void;
    use std::fs;
    use std::ptr::null_mut;

    #[link(name = "user32")]
    unsafe extern "system" {
        fn CreateWindowExW(
            ex_style: u32, class_name: *const u16, window_name: *const u16, style: u32,
            x: i32, y: i32, w: i32, h: i32, parent: *mut c_void, menu: *mut c_void,
            instance: *mut c_void, param: *mut c_void,
        ) -> *mut c_void;
        fn DefWindowProcW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn RegisterClassW(wc: *const WndClassW) -> u16;
        fn GetMessageW(msg: *mut Msg, hwnd: *mut c_void, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn PostQuitMessage(code: i32);
        fn GetWindowTextW(hwnd: *mut c_void, buf: *mut u16, max_count: i32) -> i32;
        fn SetWindowTextW(hwnd: *mut c_void, text: *const u16) -> i32;
        fn MessageBoxW(hwnd: *mut c_void, text: *const u16, caption: *const u16, utype: u32) -> i32;
        fn LoadCursorW(instance: *mut c_void, name: *const u16) -> *mut c_void;
        fn ShowWindow(hwnd: *mut c_void, cmd_show: i32) -> i32;
    }

    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }

    #[repr(C)]
    struct WndClassW {
        style: u32,
        wnd_proc: extern "system" fn(*mut c_void, u32, usize, isize) -> isize,
        cls_extra: i32,
        wnd_extra: i32,
        instance: *mut c_void,
        icon: *mut c_void,
        cursor: *mut c_void,
        background: *mut c_void,
        menu_name: *const u16,
        class_name: *const u16,
    }

    #[repr(C)]
    struct Msg {
        hwnd: *mut c_void,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
    }

    #[derive(Clone)]
    struct User {
        login: String,
        pass: String,
        name: String,
        role: String,
    }

    static mut USERS: Vec<User> = Vec::new();
    static mut CURRENT_USER: Option<User> = None;
    static mut DATA_LOG: String = String::new();

    // Элементы экрана входа / регистрации
    static mut AUTH_CONTROLS: Vec<*mut c_void> = Vec::new();
    static mut AUTH_TITLE: *mut c_void = null_mut();
    static mut IN_NAME: *mut c_void = null_mut();
    static mut LBL_NAME: *mut c_void = null_mut();
    static mut IN_LOGIN: *mut c_void = null_mut();
    static mut IN_PASS: *mut c_void = null_mut();
    static mut BTN_AUTH: *mut c_void = null_mut();

    // Элементы основного кабинета
    static mut MAIN_CONTROLS: Vec<*mut c_void> = Vec::new();
    static mut LBL_USER_INFO: *mut c_void = null_mut();
    static mut IN_FIELD1: *mut c_void = null_mut();
    static mut IN_FIELD2: *mut c_void = null_mut();
    static mut IN_FIELD3: *mut c_void = null_mut();
    static mut OUTPUT_BOX: *mut c_void = null_mut();

    fn to_wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn get_text(hwnd: *mut c_void) -> String {
        let mut buf = [0u16; 512];
        let len = unsafe { GetWindowTextW(hwnd, buf.as_mut_ptr(), 512) };
        String::from_utf16_lossy(&buf[..len as usize])
    }

    fn set_text(hwnd: *mut c_void, text: &str) {
        unsafe { SetWindowTextW(hwnd, to_wide(text).as_ptr()); }
    }

    fn alert(hwnd: *mut c_void, title: &str, text: &str) {
        unsafe { MessageBoxW(hwnd, to_wide(text).as_ptr(), to_wide(title).as_ptr(), 0x40); }
    }

    fn save_db() {
        unsafe {
            let mut content = String::new();
            for u in &USERS {
                content.push_str(&format!("USER|{}|{}|{}|{}\n", u.login, u.pass, u.name, u.role));
            }
            for line in DATA_LOG.lines() {
                if !line.trim().is_empty() {
                    content.push_str(&format!("LOG|{}\n", line));
                }
            }
            let _ = fs::write("school_db.txt", content);
        }
    }

    fn load_db() {
        unsafe {
            if let Ok(content) = fs::read_to_string("school_db.txt") {
                for line in content.lines() {
                    let parts: Vec<&str> = line.split('|').collect();
                    if parts.len() == 5 && parts[0] == "USER" {
                        USERS.push(User {
                            login: parts[1].into(),
                            pass: parts[2].into(),
                            name: parts[3].into(),
                            role: parts[4].into(),
                        });
                    } else if parts.len() >= 2 && parts[0] == "LOG" {
                        DATA_LOG.push_str(parts[1]);
                        DATA_LOG.push_str("\r\n");
                    }
                }
            }
            if DATA_LOG.is_empty() {
                DATA_LOG = String::from(
                    "=== ЖУРНАЛ И ЗАДАНИЯ ===\r\n• [Оценка] Иванов Иван | Информатика — 5\r\n• [ДЗ 10А] Математика — Решить №14–18 на стр. 45\r\n"
                );
            }
        }
    }

    unsafe fn switch_screen(is_logged_in: bool) {
        unsafe {
            let auth_vis = if is_logged_in { 0 } else { 5 };
            let main_vis = if is_logged_in { 5 } else { 0 };

            for &c in &AUTH_CONTROLS {
                ShowWindow(c, auth_vis);
            }
            for &c in &MAIN_CONTROLS {
                ShowWindow(c, main_vis);
            }

            if !is_logged_in {
                if USERS.is_empty() {
                    set_text(AUTH_TITLE, "Первый запуск: создайте аккаунт администратора");
                    ShowWindow(LBL_NAME, 5);
                    ShowWindow(IN_NAME, 5);
                    set_text(BTN_AUTH, "Создать администратора и войти");
                } else {
                    set_text(AUTH_TITLE, "Вход в личный кабинет «Школа Онлайн»");
                    ShowWindow(LBL_NAME, 0);
                    ShowWindow(IN_NAME, 0);
                    set_text(BTN_AUTH, "Войти в систему");
                }
            } else if let Some(ref u) = CURRENT_USER {
                set_text(LBL_USER_INFO, &format!("Вы вошли: {} ({})", u.name, u.role));
                set_text(OUTPUT_BOX, &DATA_LOG);
            }
        }
    }

    extern "system" fn window_proc(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize {
        match msg {
            0x0111 => {
                let id = wparam & 0xFFFF;
                unsafe {
                    match id {
                        // Кнопка входа или создания первого админа
                        100 => {
                            let login = get_text(IN_LOGIN).trim().to_string();
                            let pass = get_text(IN_PASS).trim().to_string();
                            if login.is_empty() || pass.is_empty() {
                                alert(hwnd, "Ошибка", "Заполните логин и пароль!");
                                return 0;
                            }
                            if USERS.is_empty() {
                                let mut name = get_text(IN_NAME).trim().to_string();
                                if name.is_empty() { name = "Администратор".into(); }
                                let admin = User { login, pass, name, role: "Администратор".into() };
                                USERS.push(admin.clone());
                                CURRENT_USER = Some(admin);
                                save_db();
                                set_text(IN_LOGIN, "");
                                set_text(IN_PASS, "");
                                switch_screen(true);
                            } else if let Some(u) = USERS.iter().find(|u| u.login == login && u.pass == pass).cloned() {
                                CURRENT_USER = Some(u);
                                set_text(IN_LOGIN, "");
                                set_text(IN_PASS, "");
                                switch_screen(true);
                            } else {
                                alert(hwnd, "Ошибка входа", "Неверный логин или пароль!");
                            }
                        }
                        // Кнопка "Поставить оценку"
                        201 => {
                            let f1 = get_text(IN_FIELD1).trim().to_string();
                            let f2 = get_text(IN_FIELD2).trim().to_string();
                            let f3 = get_text(IN_FIELD3).trim().to_string();
                            if f1.is_empty() || f2.is_empty() || f3.is_empty() {
                                alert(hwnd, "Внимание", "Заполните все 3 поля: Ученик, Предмет и Оценка!");
                                return 0;
                            }
                            DATA_LOG.push_str(&format!("• [Оценка] {} | {} — {}\r\n", f1, f2, f3));
                            set_text(OUTPUT_BOX, &DATA_LOG);
                            set_text(IN_FIELD1, "");
                            save_db();
                        }
                        // Кнопка "Задать ДЗ"
                        202 => {
                            let f1 = get_text(IN_FIELD1).trim().to_string();
                            let f2 = get_text(IN_FIELD2).trim().to_string();
                            let f3 = get_text(IN_FIELD3).trim().to_string();
                            if f1.is_empty() || f2.is_empty() || f3.is_empty() {
                                alert(hwnd, "Внимание", "Заполните все 3 поля: Класс, Предмет и Текст ДЗ!");
                                return 0;
                            }
                            DATA_LOG.push_str(&format!("• [ДЗ {}] {} — {}\r\n", f1, f2, f3));
                            set_text(OUTPUT_BOX, &DATA_LOG);
                            set_text(IN_FIELD3, "");
Используйте код с осторожностью.
save_db();
}
// Кнопка "Добавить пользователя" (только Админ)
203 => {
if let Some(ref u) = CURRENT_USER {
if u.role != "Администратор" {
alert(hwnd, "Доступ запрещён", "Добавлять пользователей может только Администратор!");
return 0;
}
}
let name = get_text(IN_FIELD1).trim().to_string();
let login = get_text(IN_FIELD2).trim().to_string();
let pass = get_text(IN_FIELD3).trim().to_string();
if name.is_empty() || login.is_empty() || pass.is_empty() {
alert(hwnd, "Внимание", "Укажите ФИО, Логин и Пароль в полях выше!");
return 0;
}
USERS.push(User { login: login.clone(), pass, name: name.clone(), role: "Ученик / Учитель".into() });
DATA_LOG.push_str(&format!("• [Новый пользователь] {} (логин: {})\r\n", name, login));
set_text(OUTPUT_BOX, &DATA_LOG);
set_text(IN_FIELD1, "");
set_text(IN_FIELD2, "");
set_text(IN_FIELD3, "");
save_db();
alert(hwnd, "Успешно", "Пользователь добавлен в базу школы!");
}
// Кнопка "Выйти"
204 => {
CURRENT_USER = None;
switch_screen(false);
}
_ => {}
}
}
0
}
0x0002 => {
unsafe { PostQuitMessage(0) };
0
}
_ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
}
}
pub fn run() {
unsafe {
load_db();
let h_inst = GetModuleHandleW(std::ptr::null());
let cls_name = to_wide("SchoolOnlineWin32");
let wc = WndClassW {
style: 0,
wnd_proc: window_proc,
cls_extra: 0,
wnd_extra: 0,
instance: h_inst,
icon: null_mut(),
cursor: LoadCursorW(null_mut(), 32512 as *const u16),
background: 16 as *mut c_void,
menu_name: std::ptr::null(),
class_name: cls_name.as_ptr(),
};
RegisterClassW(&wc);
let hwnd = CreateWindowExW(
0, cls_name.as_ptr(), to_wide("Школа Онлайн — Учебный портал").as_ptr(),
0x00CF0000 | 0x10000000,
180, 120, 620, 520, null_mut(), null_mut(), h_inst, null_mut(),
);
let st = to_wide("STATIC");
let ed = to_wide("EDIT");
let bt = to_wide("BUTTON");
// --- ЭКРАН АВТОРИЗАЦИИ ---
AUTH_TITLE = CreateWindowExW(0, st.as_ptr(), to_wide("").as_ptr(), 0x50000000, 40, 30, 500, 25, hwnd, null_mut(), h_inst, null_mut());
LBL_NAME = CreateWindowExW(0, st.as_ptr(), to_wide("ФИО:").as_ptr(), 0x50000000, 40, 75, 100, 22, hwnd, null_mut(), h_inst, null_mut());
IN_NAME = CreateWindowExW(0x200, ed.as_ptr(), to_wide("").as_ptr(), 0x50800000, 150, 72, 300, 25, hwnd, null_mut(), h_inst, null_mut());
let l_log = CreateWindowExW(0, st.as_ptr(), to_wide("Логин:").as_ptr(), 0x50000000, 40, 115, 100, 22, hwnd, null_mut(), h_inst, null_mut());
IN_LOGIN = CreateWindowExW(0x200, ed.as_ptr(), to_wide("").as_ptr(), 0x50800000, 150, 112, 300, 25, hwnd, null_mut(), h_inst, null_mut());
let l_pas = CreateWindowExW(0, st.as_ptr(), to_wide("Пароль:").as_ptr(), 0x50000000, 40, 155, 100, 22, hwnd, null_mut(), h_inst, null_mut());
IN_PASS = CreateWindowExW(0x200, ed.as_ptr(), to_wide("").as_ptr(), 0x50800020, 150, 152, 300, 25, hwnd, null_mut(), h_inst, null_mut());
BTN_AUTH = CreateWindowExW(0, bt.as_ptr(), to_wide("Войти").as_ptr(), 0x50000000, 150, 195, 300, 32, hwnd, 100 as *mut c_void, h_inst, null_mut());
AUTH_CONTROLS.extend([AUTH_TITLE, LBL_NAME, IN_NAME, l_log, IN_LOGIN, l_pas, IN_PASS, BTN_AUTH]);
// --- ЭКРАН ЛИЧНОГО КАБИНЕТА ---
LBL_USER_INFO = CreateWindowExW(0, st.as_ptr(), to_wide("").as_ptr(), 0x50000000, 20, 15, 440, 24, hwnd, null_mut(), h_inst, null_mut());
let btn_out = CreateWindowExW(0, bt.as_ptr(), to_wide("Выйти").as_ptr(), 0x50000000, 480, 12, 100, 26, hwnd, 204 as *mut c_void, h_inst, null_mut());
let l1 = CreateWindowExW(0, st.as_ptr(), to_wide("Поле 1 (Ученик / Класс / ФИО):").as_ptr(), 0x50000000, 20, 52, 230, 20, hwnd, null_mut(), h_inst, null_mut());
IN_FIELD1 = CreateWindowExW(0x200, ed.as_ptr(), to_wide("").as_ptr(), 0x50800000, 255, 50, 325, 24, hwnd, null_mut(), h_inst, null_mut());
let l2 = CreateWindowExW(0, st.as_ptr(), to_wide("Поле 2 (Предмет / Логин):").as_ptr(), 0x50000000, 20, 84, 230, 20, hwnd, null_mut(), h_inst, null_mut());
IN_FIELD2 = CreateWindowExW(0x200, ed.as_ptr(), to_wide("").as_ptr(), 0x50800000, 255, 82, 325, 24, hwnd, null_mut(), h_inst, null_mut());
let l3 = CreateWindowExW(0, st.as_ptr(), to_wide("Поле 3 (Оценка / ДЗ / Пароль):").as_ptr(), 0x50000000, 20, 116, 230, 20, hwnd, null_mut(), h_inst, null_mut());
IN_FIELD3 = CreateWindowExW(0x200, ed.as_ptr(), to_wide("").as_ptr(), 0x50800000, 255, 114, 325, 24, hwnd, null_mut(), h_inst, null_mut());
let b_grade = CreateWindowExW(0, bt.as_ptr(), to_wide("Поставить оценку").as_ptr(), 0x50000000, 20, 150, 175, 30, hwnd, 201 as *mut c_void, h_inst, null_mut());
let b_hw = CreateWindowExW(0, bt.as_ptr(), to_wide("Задать ДЗ").as_ptr(), 0x50000000, 205, 150, 175, 30, hwnd, 202 as *mut c_void, h_inst, null_mut());
let b_usr = CreateWindowExW(0, bt.as_ptr(), to_wide("Добавить юзера").as_ptr(), 0x50000000, 390, 150, 190, 30, hwnd, 203 as *mut c_void, h_inst, null_mut());
OUTPUT_BOX = CreateWindowExW(
0x200, ed.as_ptr(), to_wide("").as_ptr(),
0x50800804 | 0x00200000,
20, 195, 560, 265, hwnd, null_mut(), h_inst, null_mut(),
);
MAIN_CONTROLS.extend([LBL_USER_INFO, btn_out, l1, IN_FIELD1, l2, IN_FIELD2, l3, IN_FIELD3, b_grade, b_hw, b_usr, OUTPUT_BOX]);
switch_screen(false);
let mut msg: Msg = std::mem::zeroed();
while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
TranslateMessage(&msg);
DispatchMessageW(&msg);
}
}
}
}
fn main() {
#[cfg(target_os = "windows")]
win_gui::run();
#[cfg(not(target_os = "windows"))]
{
println!("Код готов для сборки в .exe на GitHub Actions!");
}
}

### 2. Файл для автосборки `.github/workflows/build.yml`
Если ещё не создали этот файл в репозитории, добавьте его с таким содержимым:

```yaml
name: Build EXE
on: [push]
jobs:
  build:
    runs-on: windows-latest
    steps:
      - uses: actions/checkout@v4
      - run: rustc -O main.rs
      - uses: actions/upload-artifact@v4
        with:
          name: school-portal
          path: main.exe
 
