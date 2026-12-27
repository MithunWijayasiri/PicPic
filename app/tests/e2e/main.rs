//! End-to-end tests: the real exe on a real window. Run with `cargo test -p imageviewer --features e2e --test e2e`.
//!
//! Controls are found by string key and accessible role, or used by shortcut, never by position or element id: a redesign keeps the tests.

mod app;

use std::path::PathBuf;

use app::{ALT, App, CONTROL, ESCAPE, F1, F10, RIGHT, Shown, picture};
use viewer_core::settings::Theme;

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
    shows(1);
    app.click("FOOTER_TOOLBAR_IMAGE_NEXT");
    shows(2);
    app.click("FOOTER_TOOLBAR_IMAGE_PREVIOUS");
    shows(1);
    app.click("FOOTER_TOOLBAR_IMAGE_PREVIOUS");
    shows(0);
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

    app.click("FOOTER_TOOLBAR_TRANSFORM_MENU");
    app.wait_string("FOOTER_TOOLBAR_TRANSFORM_CROP");
    shot("4-transform-menu");
    app.press(&[], ESCAPE);
    app.wait_string_gone("FOOTER_TOOLBAR_TRANSFORM_CROP");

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
}

#[test]
fn screenshots_dark() {
    screenshots("dark", Theme::Dark);
}

#[test]
fn screenshots_light() {
    screenshots("light", Theme::Light);
}
