//! Runs the real exe in a private registry and temp folder, drives it through Slint's test server and captures its window.
//! The test exe carries the app's manifest too, so window sizes are real pixels on a scaled display.

use std::fs::File;
use std::net::TcpListener;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::{LazyLock, Mutex, MutexGuard, PoisonError};
use std::time::{Duration, Instant};

use base64::Engine as _;
use image::{Rgba, RgbaImage};
use serde_json::{Value, json};
use viewer_core::culture::Strings;
use viewer_core::settings::{APP_KEY, Settings, Theme};
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, DIB_RGB_COLORS, DeleteDC, DeleteObject, GetDC, GetDIBits, MONITOR_DEFAULTTONULL, MonitorFromPoint, ReleaseDC, SelectObject,
};
use windows::Win32::Storage::Xps::{PRINT_WINDOW_FLAGS, PW_CLIENTONLY, PrintWindow};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GWL_EXSTYLE, GetClientRect, GetWindowLongW, GetWindowRect, GetWindowTextW, GetWindowThreadProcessId, IsWindowVisible, PW_RENDERFULLCONTENT, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOZORDER, SendMessageW, SetWindowPos, WM_NCHITTEST, WS_EX_TOPMOST,
};
use windows::core::BOOL;
use winreg::RegKey;
use winreg::enums::HKEY_CURRENT_USER;

const TIMEOUT: Duration = Duration::from_secs(20);
const POLL: Duration = Duration::from_millis(25);
/// The window's minimum size in logical px, as `frame.rs` sets it.
const MIN_WIDTH: f32 = 768.0;
const MIN_HEIGHT: f32 = 400.0;
/// Parent of the private registry keys, one per running app.
const REGISTRY_PARENT: &str = r"SOFTWARE\PicPic E2E Tests";
const LANGUAGE: &str = "en-US";

// Key codes of Slint (`slint::platform::Key`).
pub const CONTROL: &str = "\u{11}";
pub const ALT: &str = "\u{12}";
pub const ESCAPE: &str = "\u{1b}";
pub const RIGHT: &str = "\u{f703}";
pub const F1: &str = "\u{f704}";
pub const F10: &str = "\u{f70d}";
pub const F11: &str = "\u{f70e}";

/// One app at a time: another window taking the focus would close menus and drop held modifier keys.
static ONE_APP: Mutex<()> = Mutex::new(());

pub struct App {
    name: String,
    child: Child,
    agent: ureq::Agent,
    url: String,
    window: Value,
    root: Value,
    strings: Strings,
    registry: String,
    settings: Settings,
    data: tempfile::TempDir,
    _one_app: MutexGuard<'static, ()>,
}

impl App {
    /// Starts the app, with `file` on its command line, and waits until its window is up. `name` is unique per test: it names the failure screenshot.
    pub fn start(name: &str, theme: Theme, file: Option<&Path>) -> Self {
        let one_app = ONE_APP.lock().unwrap_or_else(PoisonError::into_inner);

        let data = tempfile::tempdir().expect("tempdir");
        let registry = format!(r"{REGISTRY_PARENT}\{}-{name}", std::process::id());
        let settings = Settings::at(&format!(r"{registry}\{APP_KEY}"));
        settings.set_theme(theme).expect("set the theme");
        settings.set_language(LANGUAGE).expect("set the language");

        let port = TcpListener::bind("127.0.0.1:0").and_then(|l| l.local_addr()).expect("a free port").port();
        let child = Command::new(env!("CARGO_BIN_EXE_PicPic"))
            .args(file)
            .env("SLINT_MCP_PORT", port.to_string())
            .env_remove("SLINT_BACKEND")
            .env("PICPIC_E2E_HKCU", &registry)
            // The downloaded updates live there.
            .env("LOCALAPPDATA", data.path())
            .stdin(Stdio::null())
            .stderr(File::create(data.path().join("stderr.txt")).expect("create the log"))
            .spawn()
            .expect("start the app");
        let mut app = Self {
            name: name.to_string(),
            child,
            // Not through a proxy of the environment.
            agent: ureq::Agent::config_builder().proxy(None).timeout_global(Some(TIMEOUT)).build().into(),
            url: format!("http://127.0.0.1:{port}/mcp"),
            window: Value::Null,
            root: Value::Null,
            strings: Strings::load(LANGUAGE),
            registry,
            settings,
            data,
            _one_app: one_app,
        };
        app.window = app.wait("the window", |app| app.try_call("list_windows", json!({})).ok()?["windowHandles"].get(0).cloned());
        app.root = app.call("get_window_properties", json!({ "windowHandle": app.window }))["rootElementHandle"].clone();
        app
    }

    /// Polls `condition` until it gives a value. The only way the tests wait.
    #[track_caller]
    pub fn wait<T>(&self, what: &str, mut condition: impl FnMut(&Self) -> Option<T>) -> T {
        let start = Instant::now();
        loop {
            if let Some(value) = condition(self) {
                return value;
            }
            assert!(start.elapsed() < TIMEOUT, "timed out waiting for {what}; window title: {:?}", self.title());
            std::thread::sleep(POLL);
        }
    }

    /// Calls a tool of Slint's test server.
    fn try_call(&self, tool: &str, arguments: Value) -> Result<Value, String> {
        let request = json!({ "jsonrpc": "2.0", "id": 1, "method": "tools/call", "params": { "name": tool, "arguments": arguments } });
        let response = self.agent.post(&self.url).header("Content-Type", "application/json").send(request.to_string());
        let text = response.and_then(|r| r.into_body().read_to_string()).map_err(|e| e.to_string())?;
        let response: Value = serde_json::from_str(&text).map_err(|e| e.to_string())?;
        let result = &response["result"];
        match result["content"][0]["text"].as_str() {
            Some(json) if result["isError"] != true => serde_json::from_str(json).map_err(|e| e.to_string()),
            _ => Err(text),
        }
    }

    #[track_caller]
    fn call(&self, tool: &str, arguments: Value) -> Value {
        self.try_call(tool, arguments).unwrap_or_else(|e| panic!("{tool}: {e}"))
    }

    /// The app's settings, in its private registry key.
    pub fn settings(&self) -> &Settings {
        &self.settings
    }

    /// The app's `LOCALAPPDATA`.
    pub fn local_data(&self) -> &Path {
        self.data.path()
    }

    /// The text the app shows for a key of `viewer-core/strings`.
    fn string(&self, key: &str) -> String {
        self.strings.get(key)
    }

    /// The first visible element with this accessible role and label, open menus included.
    fn find(&self, role: &str, label: &str) -> Option<Value> {
        let query = json!([{ "matchElementAccessibleRole": role }, { "matchElementAccessibleLabel": label }]);
        self.call("query_element_descendants", json!({ "elementHandle": self.root, "queryStack": query }))["elementHandles"].get(0).cloned()
    }

    /// Moves the pointer, in logical px of the window.
    #[track_caller]
    fn point_at(&self, x: f64, y: f64) {
        self.call("move_pointer", json!({ "windowHandle": self.window, "position": { "x": x, "y": y } }));
    }

    /// Puts the pointer over the picture area, which shows previous / next.
    #[track_caller]
    pub fn hover_picture(&self) {
        self.point_at(200.0, 150.0);
    }

    /// Moves the pointer to the corner of the title bar, left of the menu button: nothing is hovered.
    #[track_caller]
    pub fn leave_picture(&self) {
        self.point_at(1.0, 1.0);
    }

    /// Clicks the button named by a string key, then takes the pointer off it: no hover color or tooltip is left behind.
    #[track_caller]
    pub fn click(&self, key: &str) {
        let label = self.string(key);
        let button = self.wait(&format!("the button {label:?}"), |app| app.find("Button", &label));
        self.call("click_element", json!({ "elementHandle": button }));
        self.leave_picture();
    }

    /// Opens the menu and returns once it shows the entry named by a string key.
    #[track_caller]
    pub fn open_menu(&self, key: &str) {
        self.click("FOOTER_TOOLBAR_MENU");
        self.wait_string(key);
    }

    /// TEMPORARY: opens the menu at several window heights and prints what happens, for a failure that only CI has.
    pub fn diagnose_menu(&self) {
        for height in [None, Some(640.0), Some(560.0), Some(520.0), Some(480.0), Some(440.0), Some(400.0)] {
            if let Some(height) = height {
                if self.window_rect().is_none_or(|r| r.bottom - r.top <= height as i32) {
                    continue;
                }
                self.resize(None, Some(height));
            }
            std::thread::sleep(Duration::from_millis(500));
            for attempt in ["click", "click again", "default action"] {
                let button = self.find("Button", &self.string("FOOTER_TOOLBAR_MENU")).expect("the menu button");
                if attempt == "default action" {
                    let result = self.try_call("invoke_accessibility_action", json!({ "elementHandle": button, "action": "Default_" }));
                    eprintln!("DIAG invoke: {result:?}");
                } else {
                    self.click("FOOTER_TOOLBAR_MENU");
                }
                std::thread::sleep(Duration::from_secs(1));
                let entry = self.find("Text", &self.string("FOOTER_TOOLBAR_MENU_FILE_OPEN"));
                let properties = entry.as_ref().and_then(|e| self.try_call("get_element_properties", json!({ "elementHandle": e })).ok());
                let mut client = RECT::default();
                if let Some(hwnd) = self.hwnd() {
                    let _ = unsafe { GetClientRect(hwnd, &mut client) };
                }
                eprintln!("DIAG client {}x{} {attempt}: menu open {} {:?}", client.right, client.bottom, entry.is_some(), properties.map(|p| p["absolutePosition"].clone()));
                if let Some(image) = self.capture() {
                    let small = image::imageops::resize(&image, image.width() / 2, image.height() / 2, image::imageops::FilterType::Triangle);
                    let mut png = std::io::Cursor::new(Vec::new());
                    small.write_to(&mut png, image::ImageFormat::Png).expect("encode");
                    eprintln!("DIAGPNG {}-{} {}", client.bottom, attempt.replace(' ', "-"), base64::engine::general_purpose::STANDARD.encode(png.into_inner()));
                }
                if entry.is_some() {
                    self.press(&[], ESCAPE);
                    std::thread::sleep(Duration::from_millis(500));
                    break;
                }
            }
        }
    }

    /// Clicks the entry of the open menu named by a string key; does nothing while it is not there.
    pub fn click_entry(&self, key: &str) {
        if let Some(entry) = self.find("Text", &self.string(key)) {
            let _ = self.try_call("click_element", json!({ "elementHandle": entry }));
        }
    }

    /// Scrolls the open menu to its end, with the wheel over the entry named by a string key.
    #[track_caller]
    pub fn scroll_menu_down(&self, key: &str) {
        let entry = self.find("Text", &self.string(key)).expect("the menu entry");
        self.call("scroll_element", json!({ "elementHandle": entry, "deltaX": 0, "deltaY": -2000 }));
    }

    #[track_caller]
    pub fn wait_button_gone(&self, key: &str) {
        let label = self.string(key);
        self.wait(&format!("the button {label:?} to go away"), |app| app.find("Button", &label).is_none().then_some(()));
    }

    /// What Windows is told is at the middle of the button named by a string key (`WM_NCHITTEST`); None while it is not there.
    pub fn hit_button(&self, key: &str) -> Option<u32> {
        self.hit(&self.find("Button", &self.string(key))?)
    }

    /// The same for a text shown as such.
    pub fn hit_text(&self, text: &str) -> Option<u32> {
        self.hit(&self.find("Text", text)?)
    }

    fn hit(&self, element: &Value) -> Option<u32> {
        let properties = self.try_call("get_element_properties", json!({ "elementHandle": element })).ok()?;
        // Zeros are left out of the answer.
        let number = |group: &str, name: &str| properties[group][name].as_f64().unwrap_or(0.0);
        let hwnd = self.hwnd()?;
        let scale = f64::from(unsafe { GetDpiForWindow(hwnd) }) / 96.0;
        let mut point = POINT {
            x: ((number("absolutePosition", "x") + number("size", "width") / 2.0) * scale) as i32,
            y: ((number("absolutePosition", "y") + number("size", "height") / 2.0) * scale) as i32,
        };
        unsafe { ClientToScreen(hwnd, &mut point).ok().ok()? };
        // Screen coordinates, x in the low word.
        let lparam = (point.x as u16 as u32 | (point.y as u16 as u32) << 16) as i32 as isize;
        Some(unsafe { SendMessageW(hwnd, WM_NCHITTEST, None, Some(LPARAM(lparam))) }.0 as u32)
    }

    /// Waits until the native window is always on top, or not.
    #[track_caller]
    pub fn wait_topmost_style(&self, on: bool) {
        self.wait(&format!("always on top to be {on}"), |app| {
            let style = unsafe { GetWindowLongW(app.hwnd()?, GWL_EXSTYLE) } as u32;
            ((style & WS_EX_TOPMOST.0 != 0) == on).then_some(())
        });
    }

    /// The same, and the button named by a string key says so.
    #[track_caller]
    pub fn wait_topmost(&self, key: &str, on: bool) {
        self.wait_topmost_style(on);
        let label = self.string(key);
        self.wait(&format!("the button {label:?} to be checked: {on}"), |app| {
            let properties = app.try_call("get_element_properties", json!({ "elementHandle": app.find("Button", &label)? })).ok()?;
            // False is left out of the answer.
            (properties["accessibleCheckable"] == true && properties["accessibleChecked"].as_bool().unwrap_or(false) == on).then_some(())
        });
    }

    /// Position and size of the native window.
    pub fn window_rect(&self) -> Option<RECT> {
        let mut rect = RECT::default();
        unsafe { GetWindowRect(self.hwnd()?, &mut rect).ok()? };
        Some(rect)
    }

    /// Makes the window as narrow as the user can (the frame's minimum, which a resize from code would pass), and returns once it is.
    #[track_caller]
    pub fn narrow(&self) {
        self.resize(Some(MIN_WIDTH), None);
    }

    /// The same for both sides.
    #[track_caller]
    pub fn smallest(&self) {
        self.resize(Some(MIN_WIDTH), Some(MIN_HEIGHT));
    }

    /// Shrinks the window to these logical px; None keeps a side.
    #[track_caller]
    fn resize(&self, width: Option<f32>, height: Option<f32>) {
        let hwnd = self.hwnd().expect("a window");
        let mut before = RECT::default();
        unsafe {
            let scale = GetDpiForWindow(hwnd) as f32 / 96.0;
            GetWindowRect(hwnd, &mut before).expect("the window rect");
            let width = width.map_or(before.right - before.left, |w| (w * scale).round() as i32);
            let height = height.map_or(before.bottom - before.top, |h| (h * scale).round() as i32);
            SetWindowPos(hwnd, None, 0, 0, width, height, SWP_NOMOVE | SWP_NOZORDER | SWP_NOACTIVATE).expect("resize the window");
        }
        self.wait("a smaller window", |app| {
            let mut now = RECT::default();
            unsafe { GetWindowRect(app.hwnd()?, &mut now).ok()? };
            (now.right - now.left < before.right - before.left || now.bottom - now.top < before.bottom - before.top).then_some(())
        });
    }

    /// Presses `key` with `modifiers` held.
    #[track_caller]
    pub fn press(&self, modifiers: &[&str], key: &str) {
        let send = |text: &str, event: &str| self.call("dispatch_key_event", json!({ "windowHandle": self.window, "text": text, "eventType": event }));
        for modifier in modifiers {
            send(modifier, "Press");
        }
        send(key, "PressAndRelease");
        for modifier in modifiers.iter().rev() {
            send(modifier, "Release");
        }
    }

    #[track_caller]
    pub fn wait_text(&self, text: &str) {
        self.wait(&format!("the text {text:?}"), |app| app.find("Text", text));
    }

    /// Waits for the text of a string key.
    #[track_caller]
    pub fn wait_string(&self, key: &str) {
        self.wait_text(&self.string(key));
    }

    #[track_caller]
    pub fn wait_string_gone(&self, key: &str) {
        let text = self.string(key);
        self.wait(&format!("the text {text:?} to go away"), |app| app.find("Text", &text).is_none().then_some(()));
    }

    #[track_caller]
    pub fn wait_title(&self, what: &str, condition: impl Fn(&str) -> bool) -> String {
        self.wait(what, |app| Some(app.title()).filter(|title| condition(title)))
    }

    #[track_caller]
    pub fn wait_shown(&self, what: &str, condition: impl Fn(&Shown) -> bool) -> Shown {
        self.wait(what, |app| Shown::find(&app.capture()?).filter(&condition))
    }

    /// Title of the native window: empty while there is none.
    pub fn title(&self) -> String {
        let mut text = [0; 512];
        let length = self.hwnd().map_or(0, |hwnd| unsafe { GetWindowTextW(hwnd, &mut text) });
        String::from_utf16_lossy(&text[..length as usize])
    }

    fn hwnd(&self) -> Option<HWND> {
        struct Search {
            pid: u32,
            found: Option<HWND>,
        }
        unsafe extern "system" fn visit(hwnd: HWND, search: LPARAM) -> BOOL {
            unsafe {
                let search = &mut *(search.0 as *mut Search);
                let mut pid = 0;
                GetWindowThreadProcessId(hwnd, Some(&mut pid));
                if pid == search.pid && IsWindowVisible(hwnd).as_bool() {
                    search.found = Some(hwnd);
                }
                search.found.is_none().into()
            }
        }
        let mut search = Search { pid: self.child.id(), found: None };
        // An error only says that `visit` stopped early.
        let _ = unsafe { EnumWindows(Some(visit), LPARAM(std::ptr::from_mut(&mut search) as isize)) };
        search.found
    }

    /// Whether the whole client area is on a screen: `capture` has no pixels for the rest.
    fn on_screen(&self) -> bool {
        let Some(hwnd) = self.hwnd() else { return false };
        let mut rect = RECT::default();
        if unsafe { GetClientRect(hwnd, &mut rect) }.is_err() {
            return false;
        }
        let (right, bottom) = (rect.right - 1, rect.bottom - 1);
        [(0, 0), (right, 0), (0, bottom), (right, bottom)].into_iter().all(|(x, y)| {
            let mut corner = POINT { x, y };
            unsafe { ClientToScreen(hwnd, &mut corner).as_bool() && !MonitorFromPoint(corner, MONITOR_DEFAULTTONULL).is_invalid() }
        })
    }

    /// The window's client area, title bar included, as Windows composes it: the pixels on screen, not a second rendering by Slint.
    pub fn capture(&self) -> Option<RgbaImage> {
        let hwnd = self.hwnd()?;
        let mut rect = RECT::default();
        unsafe { GetClientRect(hwnd, &mut rect).ok()? };
        let (width, height) = (rect.right, rect.bottom);
        let mut pixels = vec![0u8; usize::try_from(width * height * 4).ok()?];
        let mut info = BITMAPINFO {
            bmiHeader: BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: width,
                // Top row first.
                biHeight: -height,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB.0,
                ..Default::default()
            },
            ..Default::default()
        };
        let captured = unsafe {
            let screen = GetDC(None);
            let dc = CreateCompatibleDC(Some(screen));
            let bitmap = CreateCompatibleBitmap(screen, width, height);
            let previous = SelectObject(dc, bitmap.into());
            let printed = PrintWindow(hwnd, dc, PRINT_WINDOW_FLAGS(PW_CLIENTONLY.0 | PW_RENDERFULLCONTENT)).as_bool();
            SelectObject(dc, previous);
            let rows = GetDIBits(dc, bitmap, 0, height as u32, Some(pixels.as_mut_ptr().cast()), &mut info, DIB_RGB_COLORS);
            let _ = DeleteObject(bitmap.into());
            let _ = DeleteDC(dc);
            ReleaseDC(None, screen);
            printed && rows == height
        };
        for pixel in pixels.as_chunks_mut::<4>().0 {
            let [b, g, r, _] = *pixel;
            *pixel = [r, g, b, 255];
        }
        RgbaImage::from_raw(width as u32, height as u32, pixels).filter(|_| captured)
    }

    /// Saves the window as `<state>.png` once it is painted and stopped changing (animations over).
    #[track_caller]
    pub fn screenshot(&self, state: &str) {
        assert!(self.on_screen(), "the window does not fit on the screen: the screenshot would be cut off");
        let mut last = (RgbaImage::default(), Instant::now());
        let settled = self.wait(&format!("the window to stop changing for {state}"), |app| {
            let image = app.capture()?;
            if image != last.0 {
                last = (image, Instant::now());
                return None;
            }
            // One color: nothing painted yet.
            let painted = image.pixels().any(|p| p != image.get_pixel(0, 0));
            (painted && last.1.elapsed() > Duration::from_millis(150)).then_some(image)
        });
        let dir = SCREENSHOTS.as_ref().expect("create the screenshot folder");
        settled.save(dir.join(format!("{state}.png"))).expect("save the screenshot");
    }
}

impl Drop for App {
    fn drop(&mut self) {
        if std::thread::panicking() {
            // No panic here: a second one aborts the run before the cleanup below.
            if let (Some(image), Ok(dir)) = (self.capture(), SCREENSHOTS.as_ref()) {
                let _ = image.save(dir.join(format!("FAILED-{}.png", self.name)));
            }
            eprintln!("--- app stderr\n{}", std::fs::read_to_string(self.data.path().join("stderr.txt")).unwrap_or_default());
        }
        let _ = self.child.kill();
        let _ = self.child.wait();
        let hkcu = RegKey::predef(HKEY_CURRENT_USER);
        let _ = hkcu.delete_subkey_all(&self.registry);
        // Fails, as it should, while another test run has a key in it.
        let _ = hkcu.delete_subkey(REGISTRY_PARENT);
    }
}

/// `target/tmp/screenshots`, emptied once per run.
static SCREENSHOTS: LazyLock<std::io::Result<PathBuf>> = LazyLock::new(|| {
    let dir = Path::new(env!("CARGO_TARGET_TMPDIR")).join("screenshots");
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)?;
    Ok(dir)
});

/// Colors of the test pictures, not used by the interface.
const COLORS: [Rgba<u8>; 4] = [Rgba([230, 30, 60, 255]), Rgba([20, 200, 90, 255]), Rgba([40, 70, 220, 255]), Rgba([240, 190, 20, 255])];

/// A picture of four colored quarters, given as indexes into `COLORS`: top left, top right, bottom left, bottom right.
pub fn picture(width: u32, height: u32, quarters: [usize; 4]) -> RgbaImage {
    RgbaImage::from_fn(width, height, |x, y| COLORS[quarters[usize::from(y >= height / 2) * 2 + usize::from(x >= width / 2)]])
}

/// A test picture found in an image, by its colors only: works wherever the interface puts it.
#[derive(Debug, PartialEq, Eq)]
pub struct Shown {
    pub width: u32,
    pub height: u32,
    pub quarters: [usize; 4],
}

impl Shown {
    pub fn find(image: &RgbaImage) -> Option<Self> {
        let (mut left, mut top, mut right, mut bottom) = (u32::MAX, u32::MAX, 0, 0);
        for (x, y, _) in image.enumerate_pixels().filter(|(_, _, p)| COLORS.contains(p)) {
            (left, top, right, bottom) = (left.min(x), top.min(y), right.max(x), bottom.max(y));
        }
        let (width, height) = ((right + 1).checked_sub(left)?, (bottom + 1).checked_sub(top)?);
        let color = |x, y| COLORS.iter().position(|c| c == image.get_pixel(left + width * x / 4, top + height * y / 4));
        Some(Self {
            width,
            height,
            quarters: [color(1, 1)?, color(3, 1)?, color(1, 3)?, color(3, 3)?],
        })
    }
}
