//! Install integration: the NSIS setup switches, the update protocol, and the toast identity.
use std::ffi::OsString;
use std::io;
use std::path::{Path, PathBuf};

use viewer_core::association::{AssociationService, FileAssociationPlan};
use viewer_core::files::SUPPORTED_FILE_TYPES;
use viewer_core::settings::Settings;
use winreg::RegKey;
use winreg::enums::*;

use crate::launch::PROTOCOL;

pub const REPOSITORY_URL: &str = "https://github.com/MithunWijayasiri/PicPic";
pub const AUMID: &str = "MithunWijayasiri.PicPic";

/// `root` is "" in production; tests pass a sandbox prefix prepended to every key path.
pub struct Integration {
    root: String,
}

/// A missing key, value or folder is `None`: removing or reading something that is already gone is not an error.
fn optional<T>(r: io::Result<T>) -> io::Result<Option<T>> {
    match r {
        Err(e) if e.kind() == io::ErrorKind::NotFound => Ok(None),
        other => other.map(Some),
    }
}

fn ignore_missing(r: io::Result<()>) -> io::Result<()> {
    optional(r).map(drop)
}

fn exe() -> Option<PathBuf> {
    std::env::current_exe().map_err(|e| eprintln!("cannot locate the executable: {e}")).ok()
}

impl Integration {
    pub fn new(root: &str) -> Self {
        Self { root: root.to_string() }
    }

    fn classes(&self, sub: &str) -> String {
        if self.root.is_empty() { format!(r"Software\Classes\{sub}") } else { format!(r"{}\Software\Classes\{sub}", self.root) }
    }

    fn hkcu() -> RegKey {
        RegKey::predef(HKEY_CURRENT_USER)
    }

    fn aumid_key(&self) -> String {
        self.classes(&format!(r"AppUserModelId\{AUMID}"))
    }

    pub fn register(&self, exe: &Path) -> io::Result<()> {
        let exe = exe.to_str().ok_or_else(|| io::Error::new(io::ErrorKind::InvalidInput, "executable path is not valid Unicode"))?;
        let (key, _) = Self::hkcu().create_subkey(self.classes(PROTOCOL))?;
        key.set_value("", &"URL:PicPic")?;
        key.set_value("URL Protocol", &"")?;
        let (cmd, _) = Self::hkcu().create_subkey(self.classes(&format!(r"{PROTOCOL}\shell\open\command")))?;
        cmd.set_value("", &format!("\"{exe}\" \"%1\""))?;
        let (id, _) = Self::hkcu().create_subkey(self.aumid_key())?;
        id.set_value("DisplayName", &"PicPic")?;
        id.set_value("IconUri", &exe)?;
        Ok(())
    }

    pub fn unregister(&self) -> io::Result<()> {
        let protocol = ignore_missing(Self::hkcu().delete_subkey_all(self.classes(PROTOCOL)));
        let identity = ignore_missing(Self::hkcu().delete_subkey_all(self.aumid_key()));
        protocol.and(identity)
    }
}

fn log(step: &str, r: io::Result<()>) {
    if let Err(e) = r {
        eprintln!("{step} failed: {e}");
    }
}

fn integrate() {
    if let Some(exe) = exe() {
        log("register integration", Integration::new("").register(&exe));
    }
}

fn uninstall() {
    if let Some(exe) = exe() {
        let plan = FileAssociationPlan::new(&exe.to_string_lossy(), &SUPPORTED_FILE_TYPES);
        log("unregister file associations", AssociationService::new("", Settings::app()).unregister(&plan));
    }
    log("unregister integration", Integration::new("").unregister());
}

pub const UNINSTALL_KEY: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\PicPic";

/// The exe sits in the folder the NSIS setup recorded as InstallLocation (case and one trailing backslash ignored).
fn nsis_location_matches(location: Option<&str>, exe: &Path) -> bool {
    let Some(location) = location.map(|l| l.strip_suffix('\\').unwrap_or(l)).filter(|l| !l.is_empty()) else { return false };
    exe.parent().and_then(Path::to_str).is_some_and(|dir| dir.eq_ignore_ascii_case(location))
}

/// An NSIS install: the copy that owns the associations and can update itself.
pub fn is_installed() -> bool {
    let location = optional(RegKey::predef(HKEY_CURRENT_USER).open_subkey(UNINSTALL_KEY).and_then(|k| k.get_value::<String, _>("InstallLocation"))).ok().flatten();
    exe().is_some_and(|exe| nsis_location_matches(location.as_deref(), &exe))
}

/// Only a real release install owns the associations: not a debug build, a loose copy or the portable zip.
fn should_register(debug: bool, installed: bool) -> bool {
    !debug && installed
}

#[derive(Debug, PartialEq)]
enum SetupAction {
    Register,
    Unregister,
}

/// `args` excludes argv[0]. The NSIS setup calls these switches after copying files and before removing them.
fn setup_action(args: &[OsString]) -> Option<SetupAction> {
    match args.first()?.to_str()? {
        "--register" => Some(SetupAction::Register),
        "--unregister" => Some(SetupAction::Unregister),
        _ => None,
    }
}

/// Handles `--register` / `--unregister` and returns true: the caller exits without opening a window.
pub fn run_setup_action() -> bool {
    let args: Vec<_> = std::env::args_os().skip(1).collect();
    match setup_action(&args) {
        Some(SetupAction::Register) => integrate(),
        Some(SetupAction::Unregister) => uninstall(),
        None => return false,
    }
    true
}

/// Re-registers the file associations when the stamp or the exe path changed (cheap no-op otherwise).
pub fn ensure_associations() {
    if !should_register(cfg!(debug_assertions), is_installed()) {
        return;
    }
    let Some(exe) = exe() else { return };
    // A lossy path must never reach the registry.
    let Some(exe) = exe.to_str().filter(|e| !e.is_empty()) else {
        return eprintln!("the executable path is not valid Unicode: file associations not written");
    };
    let plan = FileAssociationPlan::new(exe, &SUPPORTED_FILE_TYPES);
    log("register file associations", AssociationService::new("", Settings::app()).ensure_registered(&plan).map(drop));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn sandbox(name: &str) -> String {
        let root = format!(r"SOFTWARE\Mithun Wijayasiri\PicPic Tests\install-{name}");
        let _ = Integration::hkcu().delete_subkey_all(&root);
        root
    }

    fn read(root: &str, sub: &str, name: &str) -> Option<String> {
        Integration::hkcu().open_subkey(format!(r"{root}\Software\Classes\{sub}")).ok()?.get_value::<String, _>(name).ok()
    }

    fn exists(root: &str, sub: &str) -> bool {
        Integration::hkcu().open_subkey(format!(r"{root}\Software\Classes\{sub}")).is_ok()
    }

    #[test]
    fn register_writes_protocol_and_identity() {
        let root = sandbox("register");
        Integration::new(&root).register(Path::new(r"C:\Apps\PicPic.exe")).unwrap();
        assert_eq!(read(&root, PROTOCOL, "").as_deref(), Some("URL:PicPic"));
        assert_eq!(read(&root, PROTOCOL, "URL Protocol").as_deref(), Some(""));
        assert_eq!(read(&root, r"picpic\shell\open\command", "").as_deref(), Some(r#""C:\Apps\PicPic.exe" "%1""#));
        let id = format!(r"AppUserModelId\{AUMID}");
        assert_eq!(read(&root, &id, "DisplayName").as_deref(), Some("PicPic"));
        assert_eq!(read(&root, &id, "IconUri").as_deref(), Some(r"C:\Apps\PicPic.exe"));
        let _ = Integration::hkcu().delete_subkey_all(&root);
    }

    #[test]
    fn unregister_removes_everything_it_wrote() {
        let root = sandbox("unregister");
        let it = Integration::new(&root);
        it.register(Path::new(r"C:\Apps\PicPic.exe")).unwrap();
        it.unregister().unwrap();
        assert!(!exists(&root, PROTOCOL));
        assert!(!exists(&root, &format!(r"AppUserModelId\{AUMID}")));
        it.unregister().unwrap();
        let _ = Integration::hkcu().delete_subkey_all(&root);
    }

    #[test]
    fn associations_only_for_a_real_release_install() {
        assert!(should_register(false, true));
        assert!(!should_register(true, true)); // debug build
        assert!(!should_register(false, false)); // loose copy or portable zip
    }

    #[test]
    fn nsis_location_matching() {
        let exe = Path::new(r"C:\Apps\PicPic\PicPic.exe");
        assert!(nsis_location_matches(Some(r"C:\Apps\PicPic"), exe));
        assert!(nsis_location_matches(Some(r"c:\apps\picpic\"), exe));
        assert!(!nsis_location_matches(Some(r"C:\Apps\PicPic"), Path::new(r"C:\Apps\PicPic\sub\PicPic.exe")));
        assert!(!nsis_location_matches(Some(r"C:\Apps\Pic"), exe));
        assert!(!nsis_location_matches(None, exe));
        assert!(!nsis_location_matches(Some(""), exe));
    }

    #[test]
    fn setup_actions() {
        let args = |a: &[&str]| a.iter().map(OsString::from).collect::<Vec<_>>();
        assert_eq!(setup_action(&args(&["--register"])), Some(SetupAction::Register));
        assert_eq!(setup_action(&args(&["--unregister"])), Some(SetupAction::Unregister));
        for none in [&[][..], &["--REGISTER"], &[r"C:\a.jpg"], &["--register-x"]] {
            assert_eq!(setup_action(&args(none)), None);
        }
    }
}
