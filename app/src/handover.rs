//! What a newly started PicPic asks of the one already running: the message, and whether the running one takes it (`win/instance.rs` carries it).
//!
//! The bytes come from another process, so nothing in them is trusted.

use std::ffi::{OsStr, OsString};
use std::mem::discriminant;
use std::os::windows::ffi::{OsStrExt, OsStringExt};
use std::path::{Path, PathBuf};

use crate::launch::{ABOUT_URI, Launch, UPDATE_URI};

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Request {
    /// An absolute path: the two processes have different working directories.
    Open(PathBuf),
    /// Only bring the window to the front.
    Show,
    About,
    Update,
}

/// Longest path Windows knows, in UTF-16 units.
const MAX_PATH_UNITS: usize = 32767;
/// Deadline (u64) and kind (u16), little endian. The path follows in UTF-16.
const HEADER: usize = 10;
pub const MAX_BYTES: usize = HEADER + 2 * MAX_PATH_UNITS;

fn usable(path: &OsStr) -> bool {
    let mut units = 0;
    Path::new(path).is_absolute()
        && path.encode_wide().all(|unit| {
            units += 1;
            unit != 0 && units <= MAX_PATH_UNITS
        })
}

impl Request {
    /// What a command line asks for; None when only a window of its own can answer it.
    pub fn of(launch: &Launch) -> Option<Self> {
        match launch {
            Launch::File(path) => std::path::absolute(path).ok().filter(|p| usable(p.as_os_str())).map(Self::Open),
            Launch::Update => Some(Self::Update),
            Launch::About => Some(Self::About),
            Launch::None => Some(Self::Show),
            Launch::NewWindow => None,
        }
    }

    /// The command line that asks for the same.
    pub fn argument(&self) -> Option<OsString> {
        match self {
            Self::Open(path) => Some(path.clone().into_os_string()),
            Self::Show => None,
            Self::About => Some(ABOUT_URI.into()),
            Self::Update => Some(UPDATE_URI.into()),
        }
    }

    fn kind(&self) -> u16 {
        match self {
            Self::Open(_) => 1,
            Self::Show => 2,
            Self::About => 3,
            Self::Update => 4,
        }
    }

    /// `deadline`: when the sender stops waiting and opens a window itself (`GetTickCount64`).
    pub fn encode(&self, deadline: u64) -> Vec<u8> {
        let mut bytes = deadline.to_le_bytes().to_vec();
        bytes.extend(self.kind().to_le_bytes());
        if let Self::Open(path) = self {
            bytes.extend(path.as_os_str().encode_wide().flat_map(u16::to_le_bytes));
        }
        bytes
    }

    /// The deadline and the request; None for anything `encode` does not write.
    pub fn decode(bytes: &[u8]) -> Option<(u64, Self)> {
        if bytes.len() > MAX_BYTES {
            return None;
        }
        let (deadline, rest) = bytes.split_first_chunk::<8>()?;
        let (kind, path) = rest.split_first_chunk::<2>()?;
        let request = match (u16::from_le_bytes(*kind), path) {
            (1, path) => {
                let (units, []) = path.as_chunks::<2>() else { return None };
                let units: Vec<u16> = units.iter().map(|u| u16::from_le_bytes(*u)).collect();
                let path = OsString::from_wide(&units);
                if !usable(&path) {
                    return None;
                }
                Self::Open(path.into())
            }
            (2, []) => Self::Show,
            (3, []) => Self::About,
            (4, []) => Self::Update,
            _ => return None,
        };
        Some((u64::from_le_bytes(*deadline), request))
    }
}

/// Adds `request` to those not run yet. A later one of the same kind replaces the earlier: of several files the last one wins.
pub fn enqueue(queue: &mut Vec<Request>, request: Request) {
    queue.retain(|r| discriminant(r) != discriminant(&request));
    queue.push(request);
}

/// What the running window is doing.
#[derive(Debug, Clone, Copy, Default)]
pub struct Busy {
    pub closing: bool,
    /// Edits or pasted content that are not saved, or not decoded yet.
    pub unsaved: bool,
    pub cropping: bool,
    pub saving: bool,
    /// A dialog drawn in the window, About included.
    pub dialog: bool,
    pub about: bool,
    /// A native file, print or shell dialog that blocks the window.
    pub native_dialog: bool,
    pub print_wizard: bool,
}

/// Whether the running window takes the request. When not, the new process opens a window of its own.
pub fn accepts(request: &Request, busy: &Busy) -> bool {
    let working = busy.unsaved || busy.cropping || busy.saving || busy.native_dialog || busy.print_wizard;
    !busy.closing
        && match request {
            Request::Open(_) => !working && !busy.dialog,
            Request::Show => true,
            // Install in the About dialog closes the window, and edits with it.
            Request::About | Request::Update => !working && (busy.about || !busy.dialog),
        }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn open(path: &str) -> Request {
        Request::Open(path.into())
    }

    fn raw(kind: u16, units: &[u16]) -> Vec<u8> {
        let mut bytes = vec![0; 8];
        bytes.extend(kind.to_le_bytes());
        bytes.extend(units.iter().flat_map(|u| u.to_le_bytes()));
        bytes
    }

    fn wide(text: &str) -> Vec<u16> {
        text.encode_utf16().collect()
    }

    #[test]
    fn requests_round_trip() {
        let long = format!(r"C:\{}\p.png", "a".repeat(5000));
        // Windows allows names that are not valid UTF-16.
        let lone_surrogate = OsString::from_wide(&[wide(r"C:\"), vec![0xD800], wide(".png")].concat());
        for request in [
            open(r"C:\a b\photo.jpg"),
            open("C:\\\u{5199}\u{771F} \u{1F600}.png"),
            open(r"\\server\share\é.png"),
            open(&long),
            Request::Open(lone_surrogate.into()),
            Request::Show,
            Request::About,
            Request::Update,
        ] {
            assert_eq!(Request::decode(&request.encode(77)), Some((77, request)));
        }
    }

    #[test]
    fn malformed_messages_are_refused() {
        let path = wide(r"C:\a.png");
        assert!(Request::decode(&raw(1, &path)).is_some());
        for length in 0..HEADER {
            assert_eq!(Request::decode(&raw(2, &[])[..length]), None, "{length} bytes");
        }
        let mut odd = raw(1, &path);
        odd.push(0);
        assert_eq!(Request::decode(&odd), None);
        for bytes in [raw(0, &[]), raw(5, &[]), raw(u16::MAX, &path), raw(2, &path), raw(3, &path), raw(4, &path)] {
            assert_eq!(Request::decode(&bytes), None);
        }
        for path in ["", "a.png", r"..\a.png", r"C:a.png", r"\a.png", "--unregister", "picpic:update", "C:\\a\0.png"] {
            assert_eq!(Request::decode(&raw(1, &wide(path))), None, "{path:?}");
        }
    }

    #[test]
    fn oversized_messages_are_refused() {
        let path = |units: usize| [wide(r"C:\"), vec![u16::from(b'a'); units - 3]].concat();
        assert!(Request::decode(&raw(1, &path(MAX_PATH_UNITS))).is_some());
        assert_eq!(Request::decode(&raw(1, &path(MAX_PATH_UNITS + 1))), None);
        assert_eq!(Request::decode(&vec![0xFF; 4 * MAX_BYTES]), None);
    }

    #[test]
    fn a_command_line_becomes_a_request() {
        let relative = Request::of(&Launch::File("a.png".into()));
        let expected = std::env::current_dir().expect("the working directory").join("a.png");
        assert_eq!(relative, Some(Request::Open(expected)));
        assert_eq!(Request::of(&Launch::File("C:\\a\0.png".into())), None);
        assert_eq!(Request::of(&Launch::None), Some(Request::Show));
        assert_eq!(Request::of(&Launch::NewWindow), None);
        for request in [open(r"C:\a b.png"), Request::Show, Request::About, Request::Update] {
            let args: Vec<_> = request.argument().into_iter().collect();
            assert_eq!(Request::of(&crate::launch::parse_launch(&args)), Some(request));
        }
    }

    #[test]
    fn the_last_file_wins_and_the_rest_is_kept() {
        let mut queue = Vec::new();
        for request in [open(r"C:\1.png"), Request::About, open(r"C:\2.png"), Request::Show, open(r"C:\3.png")] {
            enqueue(&mut queue, request);
        }
        assert_eq!(queue, [Request::About, Request::Show, open(r"C:\3.png")]);
    }

    #[test]
    fn a_picture_is_declined_while_something_could_be_lost() {
        let file = open(r"C:\a.png");
        let idle = Busy::default();
        assert!(accepts(&file, &idle));
        for busy in [
            Busy { closing: true, ..idle },
            Busy { unsaved: true, ..idle },
            Busy { cropping: true, ..idle },
            Busy { saving: true, ..idle },
            Busy { dialog: true, ..idle },
            Busy { dialog: true, about: true, ..idle },
            Busy { native_dialog: true, ..idle },
            Busy { print_wizard: true, ..idle },
        ] {
            assert!(!accepts(&file, &busy), "{busy:?}");
            assert_eq!(accepts(&Request::Show, &busy), !busy.closing, "{busy:?}");
        }
    }

    #[test]
    fn about_is_declined_where_an_install_could_lose_work() {
        let idle = Busy::default();
        for request in [Request::About, Request::Update] {
            assert!(accepts(&request, &idle));
            assert!(accepts(&request, &Busy { dialog: true, about: true, ..idle }));
            for busy in [
                Busy { closing: true, ..idle },
                Busy { unsaved: true, ..idle },
                Busy { cropping: true, ..idle },
                Busy { saving: true, ..idle },
                Busy { dialog: true, ..idle },
                Busy { native_dialog: true, ..idle },
                Busy { print_wizard: true, ..idle },
                Busy {
                    unsaved: true,
                    dialog: true,
                    about: true,
                    ..idle
                },
            ] {
                assert!(!accepts(&request, &busy), "{busy:?}");
            }
        }
    }
}
