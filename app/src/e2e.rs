//! The one hook of the end-to-end tests (`tests/e2e`), compiled only with the `e2e` feature.

use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_ALL_ACCESS, RegOpenKeyExW, RegOverridePredefKey};
use windows::core::HSTRING;

/// `IMAGEVIEWER_E2E_HKCU` names a key below HKCU that replaces HKCU for this process, so a test never reads or writes the user's settings.
/// Panics when that fails: going on would use the real ones.
pub fn redirect_registry() {
    let Some(path) = std::env::var_os("IMAGEVIEWER_E2E_HKCU") else { return };
    let mut key = HKEY::default();
    unsafe {
        RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path.as_os_str()), None, KEY_ALL_ACCESS, &mut key).ok().expect("open the test registry key");
        RegOverridePredefKey(HKEY_CURRENT_USER, Some(key)).ok().expect("redirect HKCU");
    }
}
