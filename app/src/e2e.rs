//! The hooks of the end-to-end tests (`tests/e2e`), compiled only with the `e2e` feature: a private registry and a stand-in desktop.

use std::path::{Path, PathBuf};
use std::sync::Mutex;

use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_ALL_ACCESS, RegOpenKeyExW, RegOverridePredefKey};
use windows::core::HSTRING;

use crate::wallpaper::{Desktop, Monitor, Result, Slideshow};

/// `PICPIC_E2E_HKCU` names a key below HKCU that replaces HKCU for this process, so a test never reads or writes the user's settings.
/// Panics when that fails: going on would use the real ones.
pub fn redirect_registry() {
    let Some(path) = std::env::var_os("PICPIC_E2E_HKCU") else { return };
    let mut key = HKEY::default();
    unsafe {
        RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path.as_os_str()), None, KEY_ALL_ACCESS, &mut key).ok().expect("open the test registry key");
        RegOverridePredefKey(HKEY_CURRENT_USER, Some(key)).ok().expect("redirect HKCU");
    }
}

/// The wallpaper of the stand-in desktop; None for a plain color.
static PICTURE: Mutex<Option<PathBuf>> = Mutex::new(None);

struct FakeDesktop;

/// Some under a test (`PICPIC_E2E_HKCU` set): the machine's wallpaper is then never read or changed.
pub fn desktop() -> Option<Box<dyn Desktop>> {
    std::env::var_os("PICPIC_E2E_HKCU").map(|_| Box::new(FakeDesktop) as Box<dyn Desktop>)
}

fn picture() -> std::sync::MutexGuard<'static, Option<PathBuf>> {
    PICTURE.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

impl Desktop for FakeDesktop {
    fn position(&self) -> Result<i32> {
        Ok(4)
    }

    fn set_position(&self, _: i32) -> Result<()> {
        Ok(())
    }

    fn color(&self) -> Result<[u8; 3]> {
        Ok([0, 0, 0])
    }

    fn monitors(&self) -> Result<Vec<Monitor>> {
        Ok(vec![Monitor { id: "test".into(), attached: true }])
    }

    fn picture(&self, _: Option<&str>) -> Result<Option<PathBuf>> {
        Ok(picture().clone())
    }

    fn set_picture(&self, _: Option<&str>, file: &Path) -> Result<()> {
        *picture() = Some(file.to_path_buf());
        Ok(())
    }

    fn hide_picture(&self) -> Result<()> {
        *picture() = None;
        Ok(())
    }

    fn slideshow(&self) -> Result<Option<Slideshow>> {
        Ok(None)
    }

    fn start_slideshow(&self, _: &Slideshow) -> Result<()> {
        Ok(())
    }

    fn cached_picture(&self) -> Option<PathBuf> {
        None
    }
}
