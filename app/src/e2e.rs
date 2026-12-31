//! The hooks of the end-to-end tests (`tests/e2e`), compiled only with the `e2e` feature.

use windows::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, KEY_ALL_ACCESS, RegOpenKeyExW, RegOverridePredefKey};
use windows::core::HSTRING;

const PRIVATE_KEY: &str = "PICPIC_E2E_HKCU";

/// `PICPIC_E2E_HKCU` names a key below HKCU that replaces HKCU for this process, so a test never reads or writes the user's settings.
/// Panics when that fails: going on would use the real ones.
pub fn redirect_registry() {
    let Some(path) = std::env::var_os(PRIVATE_KEY) else { return };
    let mut key = HKEY::default();
    unsafe {
        RegOpenKeyExW(HKEY_CURRENT_USER, &HSTRING::from(path.as_os_str()), None, KEY_ALL_ACCESS, &mut key).ok().expect("open the test registry key");
        RegOverridePredefKey(HKEY_CURRENT_USER, Some(key)).ok().expect("redirect HKCU");
    }
}

/// The instance name of a test: only processes started with the same private key find each other, never a real PicPic.
pub fn private_name(name: String) -> String {
    match std::env::var(PRIVATE_KEY) {
        // A mutex name must not contain a backslash.
        Ok(key) => format!("{name}.{}", key.replace('\\', ".")),
        Err(_) => name,
    }
}
