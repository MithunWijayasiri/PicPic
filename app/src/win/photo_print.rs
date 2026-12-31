//! The Windows photo printing wizard (the Explorer's Print verb on a picture): paper sizes, layouts, copies and preview, all drawn by the system.
//! It prints files, so a modified or pasted picture goes through a PNG in a per-process temporary folder.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};

use image::RgbaImage;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use viewer_core::files::{extension_of, normalize_extension};
use windows::Win32::Foundation::{HWND, LPARAM, POINTL};
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, CoCreateInstance, IDataObject};
use windows::Win32::System::Ole::{DROPEFFECT_COPY, IDropTarget};
use windows::Win32::System::SystemServices::MK_LBUTTON;
use windows::Win32::System::Threading::GetCurrentProcessId;
use windows::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows::Win32::UI::Shell::{BHID_DataObject, IShellItem, SHCreateItemFromParsingName};
use windows::Win32::UI::WindowsAndMessaging::{
    EVENT_OBJECT_SHOW, EnumWindows, GetClassNameW, GetWindowThreadProcessId, HWND_NOTOPMOST, HWND_TOPMOST, IsWindowVisible, OBJID_WINDOW, SWP_ASYNCWINDOWPOS, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos, WINEVENT_OUTOFCONTEXT,
};
use windows::core::{BOOL, GUID, HSTRING, Result};

/// `CLSID_PrintPhotosDropTarget`: dropping files on it opens the wizard, as the shell does for the Print verb.
const CLSID_PRINT_PHOTOS: GUID = GUID::from_u128(0x60fd46de_f830_4894_a628_6fa81bc0190d);

/// Set once the wizard was opened: only then does the exit wait for its window.
static OPENED: AtomicBool = AtomicBool::new(false);

/// The main window is always on top, so the wizard has to be too.
static TOPMOST: AtomicBool = AtomicBool::new(false);

/// Formats the wizard reads through WIC on every Windows install (normalized extensions); anything else is printed from a PNG copy.
const WIZARD_FORMATS: [&str; 5] = [".jpg", ".png", ".bmp", ".gif", ".tiff"];

/// True when the file on disk can be handed to the wizard as is.
pub fn prints_as_is(path: &Path) -> bool {
    extension_of(path).is_some_and(|e| WIZARD_FORMATS.contains(&normalize_extension(&e).as_str()))
}

fn temp_dir() -> PathBuf {
    std::env::temp_dir().join(format!("PicPic-print-{}", std::process::id()))
}

/// Writes `pixels` as a PNG for the wizard. The file must outlive the wizard, so it is only removed by `cleanup` at exit.
pub fn write_temp(pixels: &RgbaImage, name: &str) -> std::result::Result<PathBuf, String> {
    let dir = temp_dir();
    std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    // shortcut: a crash leaves the folder behind, sweep old PicPic-print-* folders at startup if that ever matters.
    let stem = Path::new(name).file_stem().map_or("image".into(), |s| s.to_string_lossy().into_owned());
    let file = (0..).map(|i| dir.join(if i == 0 { format!("{stem}.png") } else { format!("{stem} ({i}).png") })).find(|p| !p.exists()).expect("unbounded range");
    // Fast compression: the copy only feeds the wizard and is deleted at exit, and it is written on the UI thread.
    let out = std::io::BufWriter::new(std::fs::File::create(&file).map_err(|e| e.to_string())?);
    pixels.write_with_encoder(PngEncoder::new_with_quality(out, CompressionType::Fast, FilterType::Adaptive)).map_err(|e| e.to_string())?;
    Ok(file)
}

/// Opens the wizard on `file`. It is modeless and lives in this process: see `wait_for_wizard`.
pub fn show(file: &Path) -> Result<()> {
    watch_dialogs();
    // SAFETY: plain COM calls on the UI thread (STA, initialised by winit); every interface is owned and released by its wrapper.
    unsafe {
        let target: IDropTarget = CoCreateInstance(&CLSID_PRINT_PHOTOS, None, CLSCTX_INPROC_SERVER)?;
        let item: IShellItem = SHCreateItemFromParsingName(&HSTRING::from(file), None)?;
        let data: IDataObject = item.BindToHandler(None, &BHID_DataObject)?;
        let mut effect = DROPEFFECT_COPY;
        target.DragEnter(&data, MK_LBUTTON, POINTL::default(), &mut effect)?;
        target.Drop(&data, MK_LBUTTON, POINTL::default(), &mut effect)?;
    }
    OPENED.store(true, Ordering::SeqCst);
    Ok(())
}

/// The wizard was opened and a dialog of this process is still up.
pub fn is_open() -> bool {
    OPENED.load(Ordering::SeqCst) && !visible_dialogs().is_empty()
}

/// After the event loop (main window hidden): keeps the process, and so an open wizard, alive until no dialog of this process is visible, then removes the temporary copies.
pub fn wait_for_wizard() {
    // The window it had to stay above is gone.
    set_topmost(false);
    while is_open() {
        // In case the wizard runs on this thread.
        super::print::pump_messages(200);
    }
    let _ = std::fs::remove_dir_all(temp_dir());
}

/// `#32770`, the class of dialogs and property sheets.
const DIALOG_CLASS: [u16; 6] = [b'#' as u16, b'3' as u16, b'2' as u16, b'7' as u16, b'7' as u16, b'0' as u16];

/// True for a visible `#32770` window (dialog or property sheet, the wizard's class).
fn is_visible_dialog(hwnd: HWND) -> bool {
    let mut class = [0u16; 8];
    // SAFETY: plain queries; a window that is gone fails them.
    let len = unsafe { if IsWindowVisible(hwnd).as_bool() { GetClassNameW(hwnd, &mut class) } else { 0 } };
    class[..len.max(0) as usize] == DIALOG_CLASS
}

/// The visible dialogs of this process.
fn visible_dialogs() -> Vec<HWND> {
    unsafe extern "system" fn visit(hwnd: HWND, found: LPARAM) -> BOOL {
        let mut pid = 0;
        // SAFETY: `hwnd` comes from EnumWindows and `found` points to the list owned by the caller below.
        unsafe {
            GetWindowThreadProcessId(hwnd, Some(&mut pid));
            if pid == GetCurrentProcessId() && is_visible_dialog(hwnd) {
                (*(found.0 as *mut Vec<HWND>)).push(hwnd);
            }
        }
        true.into()
    }
    let mut found = Vec::new();
    // SAFETY: the callback only writes `found`, which outlives the call.
    let _ = unsafe { EnumWindows(Some(visit), LPARAM(std::ptr::from_mut(&mut found) as isize)) };
    found
}

/// Keeps the wizard above other windows, or stops: the main window does not own it, so an always-on-top main window would hide it.
/// Applies to an open wizard and to one that opens later.
pub fn set_topmost(on: bool) {
    TOPMOST.store(on, Ordering::SeqCst);
    for dialog in visible_dialogs() {
        apply_topmost(dialog, on);
    }
}

fn apply_topmost(dialog: HWND, on: bool) {
    let after = if on { HWND_TOPMOST } else { HWND_NOTOPMOST };
    // SAFETY: plain call. Asynchronous: the wizard may live on another thread, which must not block this one.
    let _ = unsafe { SetWindowPos(dialog, Some(after), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE | SWP_ASYNCWINDOWPOS) };
}

/// Calls `dialog_shown` from this thread's message loop for each window this process shows: the wizard opens some time after `show`.
fn watch_dialogs() {
    static WATCHING: AtomicBool = AtomicBool::new(false);
    if WATCHING.swap(true, Ordering::SeqCst) {
        return;
    }
    // SAFETY: the callback is a plain function; the hook lives until the process ends.
    let hook = unsafe { SetWinEventHook(EVENT_OBJECT_SHOW, EVENT_OBJECT_SHOW, None, Some(dialog_shown), GetCurrentProcessId(), 0, WINEVENT_OUTOFCONTEXT) };
    if hook.is_invalid() {
        eprintln!("cannot watch for the print wizard: it may open behind an always-on-top window");
    }
}

unsafe extern "system" fn dialog_shown(_hook: HWINEVENTHOOK, _event: u32, hwnd: HWND, object: i32, _child: i32, _thread: u32, _time: u32) {
    if object == OBJID_WINDOW.0 && TOPMOST.load(Ordering::SeqCst) && is_visible_dialog(hwnd) {
        apply_topmost(hwnd, true);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn wizard_formats() {
        assert!(prints_as_is(Path::new(r"C:\a\photo.JPG")));
        assert!(prints_as_is(Path::new("b.tiff")));
        assert!(prints_as_is(Path::new("e.JFIF")));
        assert!(!prints_as_is(Path::new("c.heic")));
        assert!(!prints_as_is(Path::new("d.svg")));
        assert!(!prints_as_is(Path::new("noext")));
    }

    /// A plain dialog stands in for the wizard.
    #[test]
    fn dialogs_follow_the_always_on_top_window() {
        use crate::win::print::pump_messages;
        use windows::Win32::UI::WindowsAndMessaging::{CreateWindowExW, DestroyWindow, GWL_EXSTYLE, GetWindowLongW, SW_SHOWNOACTIVATE, ShowWindow, WINDOW_EX_STYLE, WS_EX_TOPMOST, WS_POPUP};
        use windows::core::w;

        let open = || unsafe {
            let dialog = CreateWindowExW(WINDOW_EX_STYLE(0), w!("#32770"), w!("wizard"), WS_POPUP, 0, 0, 50, 50, None, None, None, None).expect("create a dialog");
            let _ = ShowWindow(dialog, SW_SHOWNOACTIVATE);
            dialog
        };
        let wait = |dialog: HWND, on: bool| {
            let topmost = || (unsafe { GetWindowLongW(dialog, GWL_EXSTYLE) } as u32 & WS_EX_TOPMOST.0 != 0) == on;
            for _ in 0..100 {
                if topmost() {
                    return;
                }
                pump_messages(50);
            }
            panic!("the dialog did not become topmost={on}");
        };
        watch_dialogs();
        let before = open();
        wait(before, false);
        set_topmost(true);
        wait(before, true);
        let after = open();
        wait(after, true);
        set_topmost(false);
        wait(before, false);
        wait(after, false);
        for dialog in [before, after] {
            unsafe { DestroyWindow(dialog) }.expect("close the dialog");
        }
    }
}
