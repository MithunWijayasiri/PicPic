//! Command line of the exe: a file to open, the update protocol URI (from the update toast), the switch of the setup, or nothing.
use std::ffi::OsString;
use std::path::PathBuf;

pub const PROTOCOL: &str = "picpic";
pub const UPDATE_URI: &str = "picpic:update";
pub const ABOUT_URI: &str = "picpic:about";
/// The setup starts the updated app with it: the new version opens even while another copy of PicPic runs. The same text is in `installer/PicPic.nsi`.
const NEW_WINDOW: &str = "--new-window";

#[derive(Debug, PartialEq, Eq)]
pub enum Launch {
    File(PathBuf),
    Update,
    About,
    NewWindow,
    None,
}

/// `args` excludes the program name. Only the first argument counts.
#[allow(clippy::string_slice)] // `get(..scheme_len)` proves the boundary, the constants are ASCII
pub fn parse_launch(args: &[OsString]) -> Launch {
    let Some(arg) = args.first() else { return Launch::None };
    if arg == NEW_WINDOW {
        return Launch::NewWindow;
    }
    let text = arg.to_string_lossy();
    let scheme_len = PROTOCOL.len() + 1;
    if text.get(..scheme_len).is_some_and(|s| s.eq_ignore_ascii_case(&format!("{PROTOCOL}:"))) {
        // Anything else on our protocol is dropped, never opened as a file.
        let rest = &text[scheme_len..];
        return if rest == &UPDATE_URI[scheme_len..] {
            Launch::Update
        } else if rest == &ABOUT_URI[scheme_len..] {
            Launch::About
        } else {
            Launch::None
        };
    }
    Launch::File(PathBuf::from(arg))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn launch_arguments() {
        let p = |a: &[&str]| parse_launch(&a.iter().map(OsString::from).collect::<Vec<_>>());
        assert_eq!(p(&[]), Launch::None);
        assert_eq!(p(&[r"C:\a b\photo.jpg"]), Launch::File(PathBuf::from(r"C:\a b\photo.jpg")));
        assert_eq!(p(&["picpic:update"]), Launch::Update);
        assert_eq!(p(&["PICPIC:update"]), Launch::Update);
        assert_eq!(p(&["picpic:about"]), Launch::About);
        assert_eq!(p(&["PICPIC:about"]), Launch::About);
        assert_eq!(p(&["picpic:about/"]), Launch::None);
        assert_eq!(p(&["--new-window"]), Launch::NewWindow);
        // Anything else on our protocol is dropped, never opened as a file.
        assert_eq!(p(&["picpic:update/../x"]), Launch::None);
        assert_eq!(p(&[r"picpic:C:\Windows\x.png"]), Launch::None);
    }
}
