//! End-to-end tests: the real exe on a real window. Run with `cargo test -p picpic --features e2e --test e2e`.
//!
//! Controls are found by string key and accessible role, or used by shortcut, never by position or element id: a redesign keeps the tests.

mod app;

use std::path::PathBuf;

use app::{ALT, App, CONTROL, ESCAPE, F1, F10, F11, RIGHT, Shown, picture};
use viewer_core::settings::Theme;
use windows::Win32::UI::WindowsAndMessaging::{HTCAPTION, HTCLIENT};

/// The button that keeps the window above the others.
const PIN: &str = "TITLEBAR_ALWAYS_ON_TOP";

/// A temp folder of test pictures, deleted on drop.
struct Pictures(tempfile::TempDir);

impl Pictures {
    fn new() -> Self {
        Self(tempfile::tempdir().expect("tempdir"))
    }

    fn add(&self, name: &str, width: u32, height: u32, quarters: [usize; 4]) -> PathBuf {
        let path = self.0.path().join(name);
        picture(width, height, quarters).save(&path).expect("save the picture");
        path
    }

    fn add_broken(&self, name: &str) -> PathBuf {
        let path = self.0.path().join(name);
        std::fs::write(&path, b"not a picture").expect("write the file");
        path
    }
}

#[test]
fn opens_a_picture() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("open", Theme::Dark, Some(&file));
    app.wait_title("the file name in the title", |title| title.contains("photo.png"));
    app.wait_shown("the picture", |shown| shown.quarters == [0, 1, 2, 3]);
}

#[test]
fn next_and_previous_walk_the_folder() {
    let pictures = Pictures::new();
    // Natural order: 10 comes after 2.
    let quarters = [("1.png", [0, 1, 2, 3]), ("2.png", [3, 2, 1, 0]), ("10.png", [1, 0, 3, 2])];
    let files = quarters.map(|(name, quarters)| pictures.add(name, 320, 200, quarters));
    let app = App::start("folder", Theme::Dark, Some(&files[1]));
    let shows = |index: usize| {
        let (name, quarters) = quarters[index];
        app.wait_title(name, |title| title.starts_with(name));
        app.wait_shown(name, |shown| shown.quarters == quarters);
    };
    // The buttons are over the picture, and only while the pointer is there.
    let click = |key: &str| {
        app.hover_picture();
        app.click(key);
    };
    shows(1);
    app.wait_text("2 of 3");
    click("FOOTER_TOOLBAR_IMAGE_NEXT");
    shows(2);
    app.wait_text("3 of 3");
    click("FOOTER_TOOLBAR_IMAGE_PREVIOUS");
    shows(1);
    click("FOOTER_TOOLBAR_IMAGE_PREVIOUS");
    shows(0);
}

/// The buttons of the bar reach the app; the rest of it is the window's caption, so it drags, maximizes and has the system menu.
#[test]
fn bar_buttons_are_clickable_and_the_rest_drags() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    pictures.add("second.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("hit", Theme::Dark, Some(&file));
    app.wait_shown("the picture", |_| true);
    app.wait_text("1 of 2");
    let buttons = [
        "FOOTER_TOOLBAR_MENU",
        "FOOTER_TOOLBAR_IMAGE_ZOOM_OUT",
        "FOOTER_TOOLBAR_IMAGE_ZOOM_IN",
        "FOOTER_TOOLBAR_IMAGE_ZOOM_100",
        "FOOTER_TOOLBAR_TRANSFORM_ROTATE_RIGHT",
        "FOOTER_TOOLBAR_TRANSFORM_CROP",
        "FOOTER_TOOLBAR_MENU_FILE_DELETE",
        "FOOTER_TOOLBAR_MENU_FILE_INFO",
        PIN,
    ];
    let check = || {
        for key in buttons {
            app.wait(&format!("{key} to take the pointer"), |app| app.hit_button(key).filter(|&hit| hit == HTCLIENT));
        }
        for text in ["photo.png", "100%"] {
            app.wait(&format!("{text:?} to drag"), |app| app.hit_text(text).filter(|&hit| hit == HTCAPTION));
        }
    };
    check();
    // The centered buttons move with the width.
    app.narrow();
    check();
}

#[test]
fn file_info_button_opens_and_closes_the_panel() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 1200, 800, [0, 1, 2, 3]);
    let app = App::start("info", Theme::Dark, Some(&file));
    let before = app.wait_shown("the picture", |_| true);
    app.click("FOOTER_TOOLBAR_MENU_FILE_INFO");
    app.wait_string("FILE_INFORMATION_FOLDER_PATH");
    // Beside the picture, not over it: a fitted picture shrinks.
    app.wait_shown("a smaller picture", |shown| shown.width < before.width);
    app.click("FOOTER_TOOLBAR_MENU_FILE_INFO");
    app.wait_string_gone("FILE_INFORMATION_FOLDER_PATH");
    app.wait_shown("the picture as before", |shown| *shown == before);
}

#[test]
fn always_on_top_switches_by_button_and_shortcut() {
    let app = App::start("pin", Theme::Dark, None);
    app.wait_topmost(PIN, false);
    let before = app.window_rect().expect("a window");
    let same_place = |step: &str| assert_eq!(app.window_rect(), Some(before), "{step}");

    app.click(PIN);
    app.wait_topmost(PIN, true);
    same_place("switched on by the button");

    app.press(&[], F11);
    app.wait_button_gone("FOOTER_TOOLBAR_MENU");
    app.wait("the window to fill the screen", |app| app.window_rect().filter(|&rect| rect != before));
    app.wait_topmost_style(true);
    app.press(&[], F11);
    app.wait("the window to be back in place", |app| app.window_rect().filter(|&rect| rect == before));
    app.wait_topmost(PIN, true);

    app.press(&[CONTROL], "t");
    app.wait_topmost(PIN, false);
    same_place("switched off by the shortcut");

    // The shortcut works in fullscreen, where the button is hidden.
    app.press(&[], F11);
    app.wait("the window to fill the screen", |app| app.window_rect().filter(|&rect| rect != before));
    app.press(&[CONTROL], "t");
    app.wait_topmost_style(true);
    app.press(&[], F11);
    app.wait("the window to be back in place", |app| app.window_rect().filter(|&rect| rect == before));
    app.wait_topmost(PIN, true);

    app.click(PIN);
    app.wait_topmost(PIN, false);
    same_place("switched off by the button");
}

#[test]
fn zooms_in_and_out() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("zoom", Theme::Dark, Some(&file));
    let before = app.wait_shown("the picture", |_| true);
    app.click("FOOTER_TOOLBAR_IMAGE_ZOOM_IN");
    let zoomed = app.wait_shown("a larger picture", |shown| shown.width > before.width && shown.height > before.height);
    app.click("FOOTER_TOOLBAR_IMAGE_ZOOM_OUT");
    app.wait_shown("a smaller picture", |shown| shown.width < zoomed.width && shown.height < zoomed.height);
}

#[test]
fn rotates_and_saves() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("rotate", Theme::Dark, Some(&file));
    let opened = app.wait_title("the file name in the title", |title| title.contains("photo.png"));
    app.press(&[ALT], RIGHT);
    let rotated = [2, 0, 3, 1];
    app.wait_shown("the rotated picture", |shown| shown.quarters == rotated);
    app.wait_title("the mark of an unsaved change", |title| title != opened);
    app.press(&[CONTROL], "s");
    app.wait_title("the mark to go away after the save", |title| title == opened);
    let saved = image::open(&file).expect("open the saved file").to_rgba8();
    let expected = Shown { width: 200, height: 320, quarters: rotated };
    assert_eq!((saved.dimensions(), Shown::find(&saved)), ((200, 320), Some(expected)));
}

#[test]
fn a_broken_file_shows_the_error_panel() {
    let pictures = Pictures::new();
    let file = pictures.add_broken("broken.png");
    let app = App::start("broken", Theme::Dark, Some(&file));
    app.wait_string("SYSTEM_LOADING_ERROR");
    app.wait_text(&file.display().to_string());
    app.wait_title("the file name in the title", |title| title.starts_with("broken.png"));
    app.wait_text("broken.png");
}

/// The copies the app made for the desktop (a stand-in here, never the machine's).
fn wallpapers(app: &App) -> Vec<PathBuf> {
    let folder = app.local_data().join("PicPic").join("wallpaper");
    std::fs::read_dir(folder).map(|d| d.filter_map(|e| Some(e.ok()?.path())).collect()).unwrap_or_default()
}

/// Chooses an entry of the menu until `done`: an entry is off while the wallpaper change before it still runs.
fn choose(app: &App, key: &str, done: impl Fn(&App) -> bool) {
    app.open_menu(key);
    app.wait(&format!("{key} to have its effect"), |app| {
        app.click_entry(key);
        done(app).then_some(())
    });
}

fn remembers_a_wallpaper(app: &App) -> bool {
    !app.settings().wallpaper_previous().is_empty()
}

#[test]
fn sets_the_shown_picture_as_wallpaper_and_restores() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("wallpaper", Theme::Dark, Some(&file));
    app.wait_shown("the picture", |_| true);
    app.press(&[ALT], RIGHT);
    let rotated = [2, 0, 3, 1];
    app.wait_shown("the rotated picture", |shown| shown.quarters == rotated);
    assert!(!remembers_a_wallpaper(&app));

    choose(&app, "MENU_WALLPAPER_CENTER", remembers_a_wallpaper);
    let written = wallpapers(&app);
    assert_eq!(written.len(), 1, "{written:?}");
    // As shown, though not saved.
    let copy = image::open(&written[0]).expect("open the wallpaper copy").to_rgba8();
    assert_eq!(Shown::find(&copy), Some(Shown { width: 200, height: 320, quarters: rotated }));

    choose(&app, "MENU_WALLPAPER_RESTORE", |app| !remembers_a_wallpaper(app));
    // The stand-in had a plain color: the copy is no longer used.
    app.wait("the copy to be deleted", |app| wallpapers(app).is_empty().then_some(()));
}

#[test]
fn a_wallpaper_that_cannot_be_written_shows_an_error() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("wallpaper-error", Theme::Dark, Some(&file));
    app.wait_shown("the picture", |_| true);
    // A file where the folder belongs.
    std::fs::create_dir_all(app.local_data().join("PicPic")).expect("create the folder");
    std::fs::write(app.local_data().join("PicPic").join("wallpaper"), b"in the way").expect("write the file");
    app.open_menu("MENU_WALLPAPER_STRETCH");
    app.click_entry("MENU_WALLPAPER_STRETCH");
    app.wait_string("SYSTEM_WALLPAPER_ERROR");
    assert!(!remembers_a_wallpaper(&app));
}

/// TEMPORARY.
#[test]
fn zz_diagnose_menu() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("diag", Theme::Dark, Some(&file));
    app.wait_shown("the picture", |_| true);
    app.diagnose_menu();
    panic!("diagnosis printed");
}

/// At the smallest window the menu is shorter than its entries: it scrolls to them.
#[test]
fn wallpaper_entries_are_reachable_in_the_smallest_window() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("wallpaper-small", Theme::Dark, Some(&file));
    app.wait_shown("the picture", |_| true);
    app.smallest();
    app.open_menu("FOOTER_TOOLBAR_TRANSFORM_ROTATE_LEFT");
    app.scroll_menu_down("FOOTER_TOOLBAR_TRANSFORM_ROTATE_LEFT");
    app.wait("the entry to take the click", |app| {
        app.click_entry("MENU_WALLPAPER_TILE");
        remembers_a_wallpaper(app).then_some(())
    });
}

/// Not compared with anything: they are for people to look at. Each state is waited for, so a state that does not appear fails.
fn screenshots(prefix: &str, theme: Theme) {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 1200, 800, [0, 1, 2, 3]);
    pictures.add_broken("photo-broken.png");
    {
        let app = App::start(&format!("{prefix}-empty"), theme, None);
        app.screenshot(&format!("{prefix}-1-empty"));
    }
    let app = App::start(prefix, theme, Some(&file));
    let shot = |state: &str| app.screenshot(&format!("{prefix}-{state}"));
    app.wait_shown("the picture", |_| true);
    shot("2-picture");

    app.click("FOOTER_TOOLBAR_MENU");
    app.wait_string("FOOTER_TOOLBAR_MENU_FILE_OPEN");
    shot("3-menu");
    app.press(&[], ESCAPE);
    app.wait_string_gone("FOOTER_TOOLBAR_MENU_FILE_OPEN");

    app.hover_picture();
    app.wait("previous / next", |app| app.hit_button("FOOTER_TOOLBAR_IMAGE_NEXT"));
    shot("4-previous-next");
    app.leave_picture();
    app.wait_button_gone("FOOTER_TOOLBAR_IMAGE_NEXT");

    app.press(&[CONTROL], "i");
    app.wait_string("FILE_INFORMATION_FOLDER_PATH");
    shot("5-file-info");
    app.press(&[], ESCAPE);
    app.wait_string_gone("FILE_INFORMATION_FOLDER_PATH");

    app.press(&[ALT], "c");
    app.wait_string("TRANSFORM_CROP_RESET");
    shot("6-crop");
    app.press(&[], ESCAPE);
    app.wait_string_gone("TRANSFORM_CROP_RESET");

    app.press(&[], F10);
    app.wait_string("SETTINGS_FIELD_THEME");
    shot("7-settings");
    app.press(&[], ESCAPE);
    app.wait_string_gone("SETTINGS_FIELD_THEME");

    app.press(&[CONTROL], F1);
    app.wait_string("ABOUT_LINK_THIRD_PARTY_LICENSES");
    shot("8-about");
    app.press(&[], ESCAPE);
    app.wait_string_gone("ABOUT_LINK_THIRD_PARTY_LICENSES");

    // The other file of the folder.
    app.press(&[], RIGHT);
    app.wait_string("SYSTEM_LOADING_ERROR");
    shot("9-error");
    app.press(&[], RIGHT);
    app.wait_shown("the picture again", |_| true);

    // With something to restore, every wallpaper entry is on.
    choose(&app, "MENU_WALLPAPER_STRETCH", remembers_a_wallpaper);
    app.open_menu("MENU_WALLPAPER_RESTORE");
    shot("10-menu-restore");
    app.press(&[], ESCAPE);
    app.wait_string_gone("MENU_WALLPAPER_RESTORE");

    app.press(&[], F11);
    app.wait_button_gone("FOOTER_TOOLBAR_MENU");
    shot("11-fullscreen");
    app.press(&[], F11);
    app.wait("the title bar", |app| app.hit_button("FOOTER_TOOLBAR_MENU"));

    app.narrow();
    shot("12-minimum-width");

    app.click(PIN);
    app.wait_topmost(PIN, true);
    shot("13-always-on-top");

    // The menu scrolls here: its end holds the wallpaper entries.
    app.smallest();
    app.open_menu("FOOTER_TOOLBAR_TRANSFORM_ROTATE_LEFT");
    app.scroll_menu_down("FOOTER_TOOLBAR_TRANSFORM_ROTATE_LEFT");
    shot("14-menu-smallest-window");
}

#[test]
fn screenshots_dark() {
    screenshots("dark", Theme::Dark);
}

#[test]
fn screenshots_light() {
    screenshots("light", Theme::Light);
}
