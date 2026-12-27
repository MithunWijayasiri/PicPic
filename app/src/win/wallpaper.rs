//! The desktop background through `IDesktopWallpaper`, and the folder our wallpaper copies are kept in. The rules are in `crate::wallpaper`.
//! Every call asks Explorer and can take a while: use it from a worker thread.

use std::ffi::OsString;
use std::fs::File;
use std::os::windows::ffi::OsStringExt;
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use image::RgbaImage;
use viewer_core::settings::Settings;
use windows::Win32::Foundation::{COLORREF, RPC_E_CHANGED_MODE};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize};
use windows::Win32::UI::Shell::Common::ITEMIDLIST;
use windows::Win32::UI::Shell::{DESKTOP_SLIDESHOW_OPTIONS, DESKTOP_WALLPAPER_POSITION, DSS_SLIDESHOW, DesktopWallpaper, IDesktopWallpaper, ILFree, IShellItemArray, SHCreateShellItemArrayFromIDLists, SHParseDisplayName, SIGDN_DESKTOPABSOLUTEPARSING};
use windows::core::{HSTRING, PCWSTR, PWSTR};

use crate::wallpaper::{self, Desktop, Monitor, Position, Restored, Result, Slideshow};

fn text(e: windows::core::Error) -> String {
    e.to_string()
}

/// Per user, and cleared by neither the setup nor the updater (which owns `PicPic\updates` beside it). Never the temp folder.
fn folder() -> Result<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).ok_or("LOCALAPPDATA is not set")?;
    Ok(PathBuf::from(local).join("PicPic").join("wallpaper"))
}

/// One change at a time over all PicPic windows: each is its own process, and would remember or delete what another is working
/// on. Held until the file is dropped; Windows releases it when a process dies.
fn lock(folder: &Path) -> Result<File> {
    let path = folder.with_extension("lock");
    let open = || {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        // Windows refuses to lock a file opened only to append.
        let file = File::options().read(true).write(true).create(true).truncate(false).open(&path)?;
        file.lock()?;
        Ok(file)
    };
    open().map_err(|e: std::io::Error| format!("cannot lock {}: {e}", path.display()))
}

fn remember(value: &str) -> Result<()> {
    Settings::app().set_wallpaper_previous(value).map_err(|e| e.to_string())
}

/// Puts `pixels` on the desktop, see `wallpaper::set`.
pub fn set(pixels: &RgbaImage, icc: Option<&[u8]>, position: Position) -> Result<()> {
    let desktop = open()?;
    let folder = folder()?;
    // Before the settings and the desktop are read.
    let _lock = lock(&folder)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(0));
    wallpaper::set(desktop.as_ref(), &folder, position, now, |color| wallpaper::png(pixels, icc, color), &Settings::app().wallpaper_previous(), remember)
}

/// Puts the remembered wallpaper back, see `wallpaper::restore`.
pub fn restore() -> Result<Restored> {
    let desktop = open()?;
    let folder = folder()?;
    let _lock = lock(&folder)?;
    wallpaper::restore(desktop.as_ref(), &folder, &Settings::app().wallpaper_previous(), remember)
}

fn open() -> Result<Box<dyn Desktop>> {
    // The end-to-end tests must never reach the machine's desktop.
    #[cfg(feature = "e2e")]
    if let Some(fake) = crate::e2e::desktop() {
        return Ok(fake);
    }
    Ok(Box::new(Shell::open()?))
}

/// COM on this thread, for as long as the value lives.
struct Com(bool);

impl Com {
    fn start() -> Result<Self> {
        // SAFETY: balanced by `drop` when this call initialized COM.
        let result = unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED) };
        // Already initialized the other way (a test thread): usable as it is.
        if result == RPC_E_CHANGED_MODE {
            return Ok(Self(false));
        }
        result.ok().map_err(text)?;
        Ok(Self(true))
    }
}

impl Drop for Com {
    fn drop(&mut self) {
        if self.0 {
            // SAFETY: pairs with the successful `CoInitializeEx` of `start`, on the same thread.
            unsafe { CoUninitialize() };
        }
    }
}

/// Takes a string the shell allocated for the caller.
///
/// # Safety
/// `raw` is null or a NUL-terminated string from the COM task allocator, not used again.
unsafe fn take(raw: PWSTR) -> OsString {
    if raw.is_null() {
        return OsString::new();
    }
    // SAFETY: the contract above.
    unsafe {
        let value = OsString::from_wide(raw.as_wide());
        CoTaskMemFree(Some(raw.0.cast()));
        value
    }
}

/// The monitor argument: null stands for all of them.
fn pointer(monitor: Option<&HSTRING>) -> PCWSTR {
    monitor.map_or(PCWSTR::null(), |m| PCWSTR(m.as_ptr()))
}

/// The real desktop.
struct Shell {
    // Declared before `_com`: released while COM is still up.
    wallpaper: IDesktopWallpaper,
    _com: Com,
}

impl Shell {
    fn open() -> Result<Self> {
        let com = Com::start()?;
        // SAFETY: plain COM activation on this thread, initialized above.
        let wallpaper = unsafe { CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL) }.map_err(text)?;
        Ok(Self { wallpaper, _com: com })
    }
}

/// An absolute item id list, freed on drop.
struct Item(*mut ITEMIDLIST);

impl Drop for Item {
    fn drop(&mut self) {
        // SAFETY: allocated by `SHParseDisplayName` and owned by this value.
        unsafe { ILFree(Some(self.0)) };
    }
}

fn shell_items(names: &[String]) -> Result<IShellItemArray> {
    let items = names
        .iter()
        .map(|name| {
            let mut item = Item(std::ptr::null_mut());
            // SAFETY: the name lives for the call, and `item` receives a list it frees.
            unsafe { SHParseDisplayName(&HSTRING::from(name.as_str()), None, &mut item.0, 0, None) }.map_err(text)?;
            Ok(item)
        })
        .collect::<Result<Vec<_>>>()?;
    let pointers: Vec<*const ITEMIDLIST> = items.iter().map(|i| i.0.cast_const()).collect();
    // SAFETY: the lists outlive the call, which copies them.
    unsafe { SHCreateShellItemArrayFromIDLists(&pointers) }.map_err(text)
}

// SAFETY (every block below): plain calls on an interface this thread created, with arguments that outlive the call; returned strings
// are taken once.
impl Desktop for Shell {
    fn position(&self) -> Result<i32> {
        unsafe { self.wallpaper.GetPosition() }.map(|p| p.0).map_err(text)
    }

    fn set_position(&self, position: i32) -> Result<()> {
        unsafe { self.wallpaper.SetPosition(DESKTOP_WALLPAPER_POSITION(position)) }.map_err(text)
    }

    fn color(&self) -> Result<[u8; 3]> {
        // 0x00BBGGRR.
        let COLORREF(color) = unsafe { self.wallpaper.GetBackgroundColor() }.map_err(text)?;
        let [r, g, b, _] = color.to_le_bytes();
        Ok([r, g, b])
    }

    fn monitors(&self) -> Result<Vec<Monitor>> {
        let count = unsafe { self.wallpaper.GetMonitorDevicePathCount() }.map_err(text)?;
        (0..count)
            .map(|i| {
                let id = unsafe { take(self.wallpaper.GetMonitorDevicePathAt(i).map_err(text)?) }.to_string_lossy().into_owned();
                // Unplugged: S_FALSE with an empty rectangle, or an error.
                let attached = unsafe { self.wallpaper.GetMonitorRECT(&HSTRING::from(id.as_str())) }.is_ok_and(|r| r.right > r.left && r.bottom > r.top);
                Ok(Monitor { id, attached })
            })
            .collect()
    }

    fn picture(&self, monitor: Option<&str>) -> Result<Option<PathBuf>> {
        let monitor = monitor.map(HSTRING::from);
        let file = unsafe { take(self.wallpaper.GetWallpaper(pointer(monitor.as_ref())).map_err(text)?) };
        Ok(Some(PathBuf::from(file)).filter(|f| !f.as_os_str().is_empty()))
    }

    fn set_picture(&self, monitor: Option<&str>, file: &Path) -> Result<()> {
        let monitor = monitor.map(HSTRING::from);
        unsafe { self.wallpaper.SetWallpaper(pointer(monitor.as_ref()), &HSTRING::from(file)) }.map_err(text)
    }

    fn hide_picture(&self) -> Result<()> {
        // The next `SetWallpaper` or `SetSlideshow`, from anyone, enables the background again.
        unsafe { self.wallpaper.Enable(false) }.map_err(text)
    }

    fn slideshow(&self) -> Result<Option<Slideshow>> {
        let status = unsafe { self.wallpaper.GetStatus() }.map_err(text)?;
        if status.0 & DSS_SLIDESHOW.0 == 0 {
            return Ok(None);
        }
        let read = || -> Result<Slideshow> {
            let array = unsafe { self.wallpaper.GetSlideshow() }.map_err(text)?;
            let count = unsafe { array.GetCount() }.map_err(text)?;
            let items = (0..count)
                .map(|i| {
                    // The parsing name: a path for a folder or file, also readable back for a library.
                    let name = unsafe { take(array.GetItemAt(i).and_then(|item| item.GetDisplayName(SIGDN_DESKTOPABSOLUTEPARSING)).map_err(text)?) };
                    Ok(name.to_string_lossy().into_owned())
                })
                .collect::<Result<Vec<_>>>()?;
            let (mut options, mut tick_ms) = (DESKTOP_SLIDESHOW_OPTIONS::default(), 0);
            unsafe { self.wallpaper.GetSlideshowOptions(&mut options, &mut tick_ms) }.map_err(text)?;
            Ok(Slideshow { items, options: options.0, tick_ms })
        };
        match read() {
            Ok(slideshow) => Ok(Some(slideshow).filter(|s| !s.items.is_empty())),
            // Not worth refusing the change. Kept without items, so that Restore says it did not come back.
            Err(e) => {
                eprintln!("cannot read the wallpaper slideshow: {e}");
                Ok(Some(Slideshow { items: Vec::new(), options: 0, tick_ms: 0 }))
            }
        }
    }

    fn start_slideshow(&self, slideshow: &Slideshow) -> Result<()> {
        let items = shell_items(&slideshow.items)?;
        unsafe {
            self.wallpaper.SetSlideshow(&items).map_err(text)?;
            self.wallpaper.SetSlideshowOptions(DESKTOP_SLIDESHOW_OPTIONS(slideshow.options), slideshow.tick_ms).map_err(text)
        }
    }

    fn cached_picture(&self) -> Option<PathBuf> {
        let roaming = std::env::var_os("APPDATA")?;
        let file = PathBuf::from(roaming).join(r"Microsoft\Windows\Themes\TranscodedWallpaper");
        file.is_file().then_some(file)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_lock_keeps_others_out_until_it_is_dropped() {
        let dir = tempfile::tempdir().expect("tempdir");
        let folder = dir.path().join("PicPic").join("wallpaper");
        let held = lock(&folder).expect("lock");
        let other = File::options().read(true).write(true).open(folder.with_extension("lock")).expect("open the lock file");
        assert!(other.try_lock().is_err());
        drop(held);
        other.try_lock().expect("free again");
    }

    /// Reads only: no test changes the machine's wallpaper.
    #[test]
    fn reads_the_desktop() {
        let desktop = Shell::open().expect("the desktop wallpaper interface");
        desktop.position().expect("position");
        desktop.color().expect("color");
        for monitor in desktop.monitors().expect("monitors").iter().filter(|m| m.attached) {
            desktop.picture(Some(&monitor.id)).expect("the picture of a monitor");
        }
        desktop.picture(None).expect("the picture of all monitors");
        desktop.slideshow().expect("slideshow");
    }
}
