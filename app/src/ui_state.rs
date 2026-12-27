//! Pure decision logic for command availability and the title prefix (`Context.UpdateButtonsAccessiblity` in 1.x).

use crate::document::Stamp;

#[derive(Debug, Clone, Default)]
pub struct Inputs {
    pub loaded: bool,
    /// The last load failed (the error panel shows): a later fix of the file can still be reloaded.
    pub errored: bool,
    pub loading: bool,
    pub saving: bool,
    pub cropping: bool,
    pub modified: bool,
    pub has_path: bool,
    pub folder_count: usize,
    /// Index of the shown file in the folder list; `None` while the list does not hold it.
    pub folder_position: Option<usize>,
    pub has_icon_sizes: bool,
    /// Still drawn from its vector source (an SVG): editing would turn it into a raster.
    pub vector: bool,
    pub file_name: Option<String>,
    /// A wallpaper change or restore runs on its worker.
    pub wallpaper_busy: bool,
    /// The settings hold a wallpaper to restore.
    pub wallpaper_remembered: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Flags {
    pub image_commands: bool,
    pub transform: bool,
    pub save_direct: bool,
    pub open: bool,
    pub paste: bool,
    pub file_info: bool,
    pub navigate: bool,
    pub icon_strip: bool,
    pub edit_external: bool,
    pub set_wallpaper: bool,
    pub restore_wallpaper: bool,
}

/// The shown file changed on disk (an external editor saved it) and nothing of ours is at stake: it can be decoded again.
pub fn reload_needed(i: &Inputs, shown: Option<Stamp>, on_disk: impl FnOnce() -> Option<Stamp>) -> bool {
    // The file is read only once the cheap checks pass: this runs on every window activation.
    (i.loaded || i.errored) && !i.loading && !i.saving && !i.cropping && !i.modified && i.has_path && shown.is_some_and(|shown| on_disk().is_some_and(|d| d != shown))
}

/// The open cropper owns the whole surface: while it is up every image command is off. A running save turns them off too.
pub fn flags(i: &Inputs) -> Flags {
    let enabled = i.loaded && !i.cropping && !i.saving;
    Flags {
        image_commands: enabled,
        transform: enabled && !i.vector,
        save_direct: enabled && i.modified,
        open: !i.saving,
        paste: !i.saving && !i.loading,
        file_info: enabled && i.has_path,
        navigate: !i.cropping && !i.saving && i.folder_count > 1,
        // Fullscreen hides the strip in main.slint.
        icon_strip: enabled && i.has_icon_sizes,
        edit_external: enabled && i.has_path && !i.modified,
        set_wallpaper: enabled && !i.wallpaper_busy,
        // It needs no picture.
        restore_wallpaper: i.wallpaper_remembered && !i.wallpaper_busy && !i.cropping && !i.saving,
    }
}

/// Loading text while loading; otherwise the file name (or pasted-content text), with a bullet when modified. A file that failed to load
/// keeps its name; `None` when nothing is loaded.
pub fn title_prefix(i: &Inputs, loading_text: &str, pasted_text: &str) -> Option<String> {
    if i.loading {
        return Some(loading_text.to_string());
    }
    let file_name = i.file_name.as_deref().filter(|_| i.has_path);
    if !i.loaded {
        return file_name.filter(|_| i.errored).map(str::to_string);
    }
    let name = file_name.unwrap_or(pasted_text);
    Some(if i.modified { format!("\u{25CF} {name}") } else { name.to_string() })
}

/// Place of the shown file in its folder, counted from 1, and the number of files: `None` for pasted content, a single
/// picture or a folder not listed yet.
pub fn position(i: &Inputs) -> Option<(usize, usize)> {
    i.folder_position.filter(|_| i.has_path && i.folder_count > 1).map(|at| (at + 1, i.folder_count))
}

/// `format` with `{0}` as the place and `{1}` as the count.
pub fn position_text(format: &str, at: usize, of: usize) -> String {
    format.replace("{0}", &at.to_string()).replace("{1}", &of.to_string())
}

/// What Escape closes (`Context.EscapeAction`). An open dialog closes itself: its Escape never reaches this.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Target {
    Cropper,
    InfoPane,
    Fullscreen,
    Nothing,
}

/// The first open layer, from the front: cropper, info pane, fullscreen. Never quits.
pub fn escape_target(cropping: bool, info_open: bool, fullscreen: bool) -> Target {
    if cropping {
        Target::Cropper
    } else if info_open {
        Target::InfoPane
    } else if fullscreen {
        Target::Fullscreen
    } else {
        Target::Nothing
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::{Duration, SystemTime};

    fn at(n: u64) -> Option<Stamp> {
        Some((n, SystemTime::UNIX_EPOCH + Duration::from_secs(n)))
    }

    #[test]
    fn reload_needed_rules() {
        assert!(reload_needed(&file(), at(1), || at(2)));
        assert!(!reload_needed(&file(), at(1), || at(1)));
        assert!(!reload_needed(&file(), at(1), || None));
        assert!(!reload_needed(&file(), None, || at(2)));
        // No file read when the picture cannot be reloaded anyway.
        assert!(!reload_needed(&Inputs { modified: true, ..file() }, at(1), || unreachable!()));
        for i in [
            Inputs { modified: true, ..file() },
            Inputs { loading: true, ..file() },
            Inputs { saving: true, ..file() },
            Inputs { cropping: true, ..file() },
            Inputs { has_path: false, ..file() },
            Inputs { loaded: false, ..file() },
        ] {
            assert!(!reload_needed(&i, at(1), || at(2)));
        }
        // A half-written file failed to decode: the finished write must retry it.
        let errored = Inputs { loaded: false, errored: true, ..file() };
        assert!(reload_needed(&errored, at(1), || at(2)));
        assert!(!reload_needed(&errored, at(1), || at(1)));
    }

    fn file() -> Inputs {
        Inputs {
            loaded: true,
            has_path: true,
            folder_count: 3,
            file_name: Some("a.png".into()),
            ..Inputs::default()
        }
    }

    #[test]
    fn nothing_loaded() {
        let i = Inputs::default();
        assert_eq!(
            flags(&i),
            Flags {
                image_commands: false,
                transform: false,
                save_direct: false,
                open: true,
                paste: true,
                file_info: false,
                navigate: false,
                icon_strip: false,
                edit_external: false,
                set_wallpaper: false,
                restore_wallpaper: false
            }
        );
        assert_eq!(title_prefix(&i, "L", "P"), None);
    }

    #[test]
    fn loaded_unmodified() {
        let f = flags(&file());
        assert!(f.image_commands && f.navigate && f.file_info && !f.save_direct && !f.icon_strip);
        assert_eq!(title_prefix(&file(), "L", "P").as_deref(), Some("a.png"));
    }

    #[test]
    fn failed_file_keeps_its_name() {
        let i = Inputs { loaded: false, errored: true, ..file() };
        assert_eq!(title_prefix(&i, "L", "P").as_deref(), Some("a.png"));
        assert_eq!(title_prefix(&Inputs { loading: true, ..i.clone() }, "L", "P").as_deref(), Some("L"));
        // Pasted content that failed has no name.
        assert_eq!(title_prefix(&Inputs { has_path: false, file_name: None, ..i }, "L", "P"), None);
    }

    #[test]
    fn vector_keeps_image_commands_but_not_transform() {
        let i = Inputs { vector: true, ..file() };
        assert!(flags(&i).image_commands && !flags(&i).transform);
        assert!(flags(&file()).transform);
    }

    #[test]
    fn edit_external_needs_a_saved_file() {
        assert!(flags(&file()).edit_external);
        assert!(!flags(&Inputs { modified: true, ..file() }).edit_external);
        assert!(
            !flags(&Inputs {
                loaded: true,
                modified: true,
                ..Inputs::default()
            })
            .edit_external
        );
        assert!(!flags(&Inputs { loaded: true, ..Inputs::default() }).edit_external);
        assert!(!flags(&Inputs { cropping: true, ..file() }).edit_external);
        assert!(!flags(&Inputs { saving: true, ..file() }).edit_external);
        assert!(!flags(&Inputs::default()).edit_external);
    }

    #[test]
    fn set_wallpaper_needs_a_picture() {
        assert!(flags(&file()).set_wallpaper);
        // Pasted content has no file, but it is a picture.
        assert!(flags(&Inputs { loaded: true, ..Inputs::default() }).set_wallpaper);
        for i in [Inputs::default(), Inputs { cropping: true, ..file() }, Inputs { saving: true, ..file() }, Inputs { wallpaper_busy: true, ..file() }] {
            assert!(!flags(&i).set_wallpaper);
        }
    }

    #[test]
    fn restore_wallpaper_needs_a_remembered_one() {
        assert!(!flags(&file()).restore_wallpaper);
        let remembered = Inputs { wallpaper_remembered: true, ..file() };
        assert!(flags(&remembered).restore_wallpaper);
        // Without a picture too.
        assert!(flags(&Inputs { wallpaper_remembered: true, ..Inputs::default() }).restore_wallpaper);
        for i in [Inputs { cropping: true, ..remembered.clone() }, Inputs { saving: true, ..remembered.clone() }, Inputs { wallpaper_busy: true, ..remembered }] {
            assert!(!flags(&i).restore_wallpaper);
        }
    }

    #[test]
    fn modified() {
        let i = Inputs { modified: true, ..file() };
        assert!(flags(&i).save_direct);
        assert_eq!(title_prefix(&i, "L", "P").as_deref(), Some("\u{25CF} a.png"));
    }

    #[test]
    fn pasted() {
        let i = Inputs {
            loaded: true,
            modified: true,
            ..Inputs::default()
        };
        assert!(flags(&i).image_commands && !flags(&i).file_info);
        assert_eq!(title_prefix(&i, "L", "P").as_deref(), Some("\u{25CF} P"));
    }

    #[test]
    fn cropping_disables_everything() {
        let i = Inputs {
            cropping: true,
            modified: true,
            has_icon_sizes: true,
            ..file()
        };
        assert_eq!(
            flags(&i),
            Flags {
                image_commands: false,
                transform: false,
                save_direct: false,
                open: true,
                paste: true,
                file_info: false,
                navigate: false,
                icon_strip: false,
                edit_external: false,
                set_wallpaper: false,
                restore_wallpaper: false
            }
        );
    }

    #[test]
    fn saving_disables_everything_and_keeps_the_title() {
        let i = Inputs {
            saving: true,
            modified: true,
            has_icon_sizes: true,
            ..file()
        };
        assert_eq!(
            flags(&i),
            Flags {
                image_commands: false,
                transform: false,
                save_direct: false,
                open: false,
                paste: false,
                file_info: false,
                navigate: false,
                icon_strip: false,
                edit_external: false,
                set_wallpaper: false,
                restore_wallpaper: false
            }
        );
        assert!(flags(&file()).open);
        assert_eq!(title_prefix(&i, "L", "P").as_deref(), Some("\u{25CF} a.png"));
    }

    #[test]
    fn position_counts_from_one_in_a_folder_of_several() {
        let i = Inputs {
            folder_position: Some(11),
            folder_count: 48,
            ..file()
        };
        assert_eq!(position(&i), Some((12, 48)));
        // Pasted content keeps the folder list, a lone picture has nothing to count, and an unlisted file has no place.
        assert_eq!(position(&Inputs { has_path: false, ..i.clone() }), None);
        assert_eq!(
            position(&Inputs {
                folder_count: 1,
                folder_position: Some(0),
                ..file()
            }),
            None
        );
        assert_eq!(position(&Inputs { folder_position: None, ..i }), None);
        assert_eq!(position(&Inputs::default()), None);
    }

    #[test]
    fn position_text_fills_both_places() {
        assert_eq!(position_text("{0} of {1}", 12, 48), "12 of 48");
        assert_eq!(position_text("{1}: {0}", 1, 2), "2: 1");
    }

    #[test]
    fn paste_waits_for_a_load() {
        assert!(flags(&file()).paste);
        assert!(!flags(&Inputs { loading: true, ..file() }).paste);
        assert!(flags(&Inputs::default()).paste);
    }

    #[test]
    fn single_file_cannot_navigate() {
        assert!(!flags(&Inputs { folder_count: 1, ..file() }).navigate);
    }

    #[test]
    fn icon_strip_needs_icon_sizes() {
        assert!(flags(&Inputs { has_icon_sizes: true, ..file() }).icon_strip);
    }

    #[test]
    fn escape_backs_out_by_priority_and_never_quits() {
        use Target::*;
        assert_eq!(escape_target(true, true, true), Cropper);
        assert_eq!(escape_target(false, true, true), InfoPane);
        assert_eq!(escape_target(false, false, true), Fullscreen);
        assert_eq!(escape_target(false, false, false), Nothing);
        assert_eq!(escape_target(true, false, false), Cropper);
        assert_eq!(escape_target(false, true, false), InfoPane);
    }

    #[test]
    fn loading_title() {
        let i = Inputs { loading: true, ..Inputs::default() };
        assert_eq!(title_prefix(&i, "Loading", "P").as_deref(), Some("Loading"));
    }
}
