//! Set as wallpaper: the shown picture is written as a PNG and handed to Windows through `IDesktopWallpaper`.

use std::fs::File;
use std::io::{BufWriter, Write};
use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{SystemTime, UNIX_EPOCH};

use image::RgbaImage;
use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use windows::Win32::System::Com::{CLSCTX_ALL, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoUninitialize};
use windows::Win32::UI::Shell::{DESKTOP_WALLPAPER_POSITION, DesktopWallpaper, IDesktopWallpaper};
use windows::core::{HSTRING, PCWSTR};

type Result<T> = std::result::Result<T, String>;

fn text<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// Puts `pixels` on every monitor. Call it from a worker thread: the encoding and Explorer both take a while.
pub fn set(pixels: &RgbaImage, position: DESKTOP_WALLPAPER_POSITION) -> Result<()> {
    // Two quick choices must not delete each other's files.
    static ONE_AT_A_TIME: Mutex<()> = Mutex::new(());
    let _one = ONE_AT_A_TIME.lock().unwrap_or_else(PoisonError::into_inner);
    // Per user, lasting, and cleared by neither the setup nor the updater. Never the temp folder.
    let local = std::env::var_os("LOCALAPPDATA").filter(|v| !v.is_empty()).ok_or("LOCALAPPDATA is not set")?;
    let folder = PathBuf::from(local).join("PicPic").join("wallpaper");
    let file = write(&folder, pixels)?;
    apply(&file, position).map_err(text)?;
    // Only the file on the desktop is kept, so they do not pile up.
    for old in std::fs::read_dir(&folder).into_iter().flatten().flatten().map(|e| e.path()).filter(|p| p != &file) {
        if let Err(e) = std::fs::remove_file(&old) {
            eprintln!("cannot delete the old wallpaper {}: {e}", old.display());
        }
    }
    Ok(())
}

/// A new name each time, so that Windows sees a new picture.
fn write(folder: &Path, pixels: &RgbaImage) -> Result<PathBuf> {
    std::fs::create_dir_all(folder).map_err(text)?;
    let now = SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |d| d.as_millis());
    let file = folder.join(format!("{now}.png"));
    let mut out = BufWriter::new(File::create(&file).map_err(text)?);
    pixels.write_with_encoder(PngEncoder::new_with_quality(&mut out, CompressionType::Fast, FilterType::Adaptive)).map_err(text)?;
    // Dropping the writer would swallow a write error.
    out.flush().map_err(text)?;
    Ok(file)
}

fn apply(file: &Path, position: DESKTOP_WALLPAPER_POSITION) -> windows::core::Result<()> {
    // The end-to-end tests must never reach the machine's desktop.
    #[cfg(feature = "e2e")]
    if std::env::var_os("PICPIC_E2E_HKCU").is_some() {
        return Ok(());
    }
    // SAFETY: plain COM calls on this thread. The interface is released before COM is closed, and the arguments outlive the calls.
    unsafe {
        CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()?;
        let result = CoCreateInstance(&DesktopWallpaper, None, CLSCTX_ALL).and_then(|desktop: IDesktopWallpaper| {
            desktop.SetPosition(position)?;
            desktop.SetWallpaper(PCWSTR::null(), &HSTRING::from(file))
        });
        CoUninitialize();
        result
    }
}
