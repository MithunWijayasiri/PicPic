//! End-to-end tests: the real exe on a real window. Run with `cargo test -p picpic --features e2e --test e2e`.
//!
//! Controls are found by string key and accessible role, or used by shortcut, never by position or element id: a redesign keeps the tests.

mod app;

use std::path::{Path, PathBuf};
use std::rc::Rc;

use app::{ALT, App, CONTROL, ESCAPE, Environment, F1, F10, F11, RIGHT, Shown, TAB, picture, wait_until};
use viewer_core::settings::{OpenIn, Theme, WindowState};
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

/// The name in the bar was once cut off at the width of the "Loading" text before it, whatever its length.
#[test]
fn the_file_name_gets_the_width_it_needs() {
    let pictures = Pictures::new();
    let short = pictures.add("1.png", 320, 200, [0, 1, 2, 3]);
    let long = "2 with a longer name.png";
    pictures.add(long, 320, 200, [3, 2, 1, 0]);
    let app = App::start("name", Theme::Dark, Some(&short));
    let short = app.wait("the short name", |app| app.text_width("1.png"));
    app.hover_picture();
    app.click("FOOTER_TOOLBAR_IMAGE_NEXT");
    app.wait("more room for the long name", |app| app.text_width(long).filter(|&width| width > short * 2.0));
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

/// The files the app wrote for the desktop. Under a test it does not hand them to Windows.
fn wallpapers(app: &App) -> Vec<PathBuf> {
    let folder = app.local_data().join("PicPic").join("wallpaper");
    std::fs::read_dir(folder).map(|d| d.filter_map(|e| Some(e.ok()?.path())).collect()).unwrap_or_default()
}

/// Waits for one complete wallpaper file, other than `old`, and returns it with its picture.
#[track_caller]
fn wait_wallpaper(app: &App, old: Option<&PathBuf>) -> (PathBuf, image::RgbaImage) {
    app.wait("a new wallpaper file, and only it", |app| {
        let [file] = &wallpapers(app)[..] else { return None };
        if Some(file) == old {
            return None;
        }
        Some((file.clone(), image::open(file).ok()?.to_rgba8()))
    })
}

#[test]
fn sets_the_shown_picture_as_wallpaper() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("wallpaper", Theme::Dark, Some(&file));
    app.wait_shown("the picture", |_| true);
    app.press(&[ALT], RIGHT);
    let rotated = [2, 0, 3, 1];
    app.wait_shown("the rotated picture", |shown| shown.quarters == rotated);

    app.open_menu("MENU_WALLPAPER");
    app.click_entry("MENU_WALLPAPER");
    let (first, copy) = wait_wallpaper(&app, None);
    // As shown, though not saved.
    assert_eq!(Shown::find(&copy), Some(Shown { width: 200, height: 320, quarters: rotated }));

    // Picking a style sets nothing and keeps the menu open for the entry. The next one replaces the file.
    app.open_menu("MENU_WALLPAPER");
    app.click_entry("MENU_WALLPAPER_TILE");
    app.wait_string("MENU_WALLPAPER");
    assert_eq!(wallpapers(&app), std::slice::from_ref(&first));
    app.click_entry("MENU_WALLPAPER");
    wait_wallpaper(&app, Some(&first));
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
    app.open_menu("MENU_WALLPAPER");
    app.click_entry("MENU_WALLPAPER");
    app.wait_string("SYSTEM_WALLPAPER_ERROR");
}

/// At the smallest window the menu is shorter than its entries: it scrolls to them.
#[test]
fn the_wallpaper_entry_is_reachable_in_the_smallest_window() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("wallpaper-small", Theme::Dark, Some(&file));
    app.wait_shown("the picture", |_| true);
    app.smallest();
    app.open_menu("FOOTER_TOOLBAR_TRANSFORM_ROTATE_LEFT");
    app.scroll_menu_down("FOOTER_TOOLBAR_TRANSFORM_ROTATE_LEFT");
    app.wait("the entry to take the click", |app| {
        app.click_entry("MENU_WALLPAPER");
        (!wallpapers(app).is_empty()).then_some(())
    });
}

#[test]
fn an_empty_window_shows_the_welcome_screen_until_a_picture_opens() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("welcome", Theme::Dark, None);
    app.wait_string("WELCOME_DROP");
    app.wait("the button to take the pointer", |app| app.hit_button("WELCOME_OPEN").filter(|&hit| hit == HTCLIENT));
    assert_eq!(app.client_size(), Some((1000, 680)));
    let before = app.window_rect();
    // The keyboard is on the button, which goes away with the welcome screen.
    app.press(&[], TAB);
    app.hand_over(Some(&file));
    app.wait_shown("the picture", |shown| shown.quarters == [0, 1, 2, 3]);
    app.wait_string_gone("WELCOME_DROP");
    app.wait_button_gone("WELCOME_OPEN");
    // Winit grows the window when a size limit changes.
    assert_eq!(app.window_rect(), before);
    app.press(&[ALT], RIGHT);
    app.wait_shown("the shortcuts to work", |shown| shown.quarters == [2, 0, 3, 1]);
}

#[test]
fn a_broken_file_has_no_welcome_screen() {
    let pictures = Pictures::new();
    let file = pictures.add_broken("broken.png");
    let app = App::start("welcome-broken", Theme::Dark, Some(&file));
    app.wait_string("SYSTEM_LOADING_ERROR");
    app.wait_string_gone("WELCOME_DROP");
}

#[test]
fn a_start_without_a_picture_is_never_maximized() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let environment = Rc::new(Environment::new("state", Theme::Dark));
    let settings = environment.settings();
    settings.set_window_state(WindowState::Maximized).expect("set the state");
    settings.set_open_in(OpenIn::NewWindow).expect("set the window to open in");

    let empty = App::start_in("state-empty", environment.clone(), None);
    empty.wait_string("WELCOME_DROP");
    assert_eq!(empty.state(), Some(WindowState::Normal));
    // Nor does coming back from the taskbar count as the user's choice.
    empty.minimize();
    empty.restore();
    assert_eq!(settings.window_state(), WindowState::Maximized);

    let app = App::start_in("state-picture", environment, Some(&file));
    app.wait_shown("the picture", |_| true);
    app.wait_state(WindowState::Maximized);
    assert_eq!(settings.window_state(), WindowState::Maximized);
}

#[test]
fn a_second_launch_opens_its_picture_in_the_first_window() {
    let pictures = Pictures::new();
    let first = pictures.add("first.png", 320, 200, [0, 1, 2, 3]);
    let second = pictures.add("second \u{5199}\u{771F} \u{e9}.png", 320, 200, [3, 2, 1, 0]);
    let app = App::start("one-window", Theme::Dark, Some(&first));
    app.wait_shown("the first picture", |shown| shown.quarters == [0, 1, 2, 3]);
    let before = app.window_rect();
    app.hand_over(Some(&second));
    app.wait_title("the second file name in the title", |title| title.starts_with("second \u{5199}\u{771F} \u{e9}.png"));
    app.wait_shown("the second picture", |shown| shown.quarters == [3, 2, 1, 0]);
    assert_eq!(app.window_rect(), before);
}

#[test]
fn a_second_launch_without_a_file_keeps_the_picture() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("one-window-show", Theme::Dark, Some(&file));
    let shown = app.wait_shown("the picture", |_| true);
    let title = app.title();
    app.minimize();
    app.hand_over(None);
    app.wait_state(WindowState::Normal);
    app.wait_shown("the same picture", |now| *now == shown);
    assert_eq!(app.title(), title);
}

#[test]
fn a_minimized_window_comes_back_maximized_for_the_next_picture() {
    let pictures = Pictures::new();
    let first = pictures.add("first.png", 320, 200, [0, 1, 2, 3]);
    let second = pictures.add("second.png", 320, 200, [3, 2, 1, 0]);
    let app = App::start("one-window-state", Theme::Dark, Some(&first));
    app.wait_shown("the first picture", |_| true);
    app.maximize();
    app.minimize();
    app.hand_over(Some(&second));
    app.wait_state(WindowState::Maximized);
    app.wait_shown("the second picture", |shown| shown.quarters == [3, 2, 1, 0]);
}

#[test]
fn an_unsaved_edit_sends_the_next_picture_to_a_window_of_its_own() {
    let pictures = Pictures::new();
    let first = pictures.add("first.png", 320, 200, [0, 1, 2, 3]);
    let second = pictures.add("second.png", 320, 200, [3, 2, 1, 0]);
    let app = App::start("unsaved", Theme::Dark, Some(&first));
    app.wait_shown("the first picture", |_| true);
    app.press(&[ALT], RIGHT);
    let rotated = [2, 0, 3, 1];
    app.wait_shown("the rotated picture", |shown| shown.quarters == rotated);
    let title = app.wait_title("the mark of an unsaved change", |title| !title.starts_with("first.png"));

    let other = app.start_beside("unsaved-other", Some(&second));
    other.wait_shown("the second picture", |shown| shown.quarters == [3, 2, 1, 0]);
    app.wait_shown("the edit", |shown| shown.quarters == rotated);
    assert_eq!(app.title(), title);
}

#[test]
fn an_open_dialog_keeps_its_window() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let app = App::start("dialog", Theme::Dark, None);
    app.press(&[], F10);
    app.wait_string("SETTINGS_FIELD_THEME");
    let other = app.start_beside("dialog-other", Some(&file));
    other.wait_shown("the picture", |_| true);
    app.wait_string("SETTINGS_FIELD_THEME");
}

/// The toast buttons launch these addresses. No download: that needs the network.
#[test]
fn an_about_launch_opens_the_dialog_where_no_edit_can_be_lost() {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 320, 200, [0, 1, 2, 3]);
    let about = Some(Path::new("picpic:about"));
    let app = App::start("about", Theme::Dark, Some(&file));
    app.wait_shown("the picture", |_| true);
    app.hand_over(about);
    app.wait_string("ABOUT_LINK_THIRD_PARTY_LICENSES");
    // The licenses would hide the update that the notification is about.
    app.click_entry("ABOUT_LINK_THIRD_PARTY_LICENSES");
    app.wait_string_gone("ABOUT_AUTHOR");
    app.hand_over(about);
    app.wait_string("ABOUT_AUTHOR");
    app.press(&[], ESCAPE);
    app.wait_string_gone("ABOUT_LINK_THIRD_PARTY_LICENSES");

    app.press(&[ALT], RIGHT);
    let rotated = [2, 0, 3, 1];
    app.wait_shown("the rotated picture", |shown| shown.quarters == rotated);
    app.wait_title("the mark of an unsaved change", |title| !title.starts_with("photo.png"));
    let other = app.start_beside("about-other", about);
    other.wait_string("ABOUT_LINK_THIRD_PARTY_LICENSES");
    app.wait_shown("the edit", |shown| shown.quarters == rotated);
}

/// Chosen in the dialog, so this covers its wiring too.
#[test]
fn the_setting_opens_each_picture_in_a_new_window() {
    let pictures = Pictures::new();
    let first = pictures.add("first.png", 320, 200, [0, 1, 2, 3]);
    let second = pictures.add("second.png", 320, 200, [3, 2, 1, 0]);
    let mut app = App::start("new-window", Theme::Dark, Some(&first));
    app.wait_shown("the first picture", |_| true);
    app.press(&[], F10);
    app.choose_last("SETTINGS_FIELD_OPEN_IN", "SETTINGS_FIELD_OPEN_IN_NEW_WINDOW");
    app.wait("the setting to be saved", |app| (app.settings().open_in() == OpenIn::NewWindow).then_some(()));
    app.press(&[], ESCAPE);
    app.wait_string_gone("SETTINGS_FIELD_THEME");

    let other = app.start_beside("new-window-other", Some(&second));
    other.wait_shown("the second picture", |shown| shown.quarters == [3, 2, 1, 0]);
    app.wait_shown("the first picture", |shown| shown.quarters == [0, 1, 2, 3]);
    assert!(!app.has_exited());
}

/// As Explorer does for several selected files. How many windows open depends on how fast the first one starts.
#[test]
fn simultaneous_starts_end_in_a_window() {
    let pictures = Pictures::new();
    let files: Vec<_> = (0..5).map(|i| pictures.add(&format!("photo{i}.png"), 320, 200, [0, 1, 2, 3])).collect();
    let environment = Environment::new("simultaneous", Theme::Dark);
    let mut processes: Vec<_> = files.iter().map(|file| environment.launch(Some(file))).collect();
    let windows = wait_until("each process to show a picture or to exit", || {
        let mut windows = 0;
        for process in &mut processes {
            match process.exited() {
                Some(status) => assert!(status.success(), "{status}"),
                None if process.title().starts_with("photo") => windows += 1,
                None => return None,
            }
        }
        Some(windows)
    });
    assert!(windows >= 1, "no window is left");
}

/// Not compared with anything: they are for people to look at. Each state is waited for, so a state that does not appear fails.
fn screenshots(prefix: &str, theme: Theme) {
    let pictures = Pictures::new();
    let file = pictures.add("photo.png", 1200, 800, [0, 1, 2, 3]);
    pictures.add_broken("photo-broken.png");
    {
        let app = App::start(&format!("{prefix}-empty"), theme, None);
        app.wait_string("WELCOME_DROP");
        app.screenshot(&format!("{prefix}-1-empty"));
        app.smallest();
        app.screenshot(&format!("{prefix}-1-empty-smallest-window"));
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
    app.wait_string("SETTINGS_FIELD_OPEN_IN");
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

    app.press(&[], F11);
    app.wait_button_gone("FOOTER_TOOLBAR_MENU");
    shot("10-fullscreen");
    app.press(&[], F11);
    app.wait("the title bar", |app| app.hit_button("FOOTER_TOOLBAR_MENU"));

    app.narrow();
    shot("11-minimum-width");

    app.click(PIN);
    app.wait_topmost(PIN, true);
    shot("12-always-on-top");

    // The menu scrolls here: the wallpaper entry is near its end, shown with another style than the default of "3-menu".
    app.smallest();
    app.open_menu("FOOTER_TOOLBAR_TRANSFORM_ROTATE_LEFT");
    app.scroll_menu_down("FOOTER_TOOLBAR_TRANSFORM_ROTATE_LEFT");
    app.click_entry("MENU_WALLPAPER_TILE");
    shot("13-menu-smallest-window");
}

#[test]
fn screenshots_dark() {
    screenshots("dark", Theme::Dark);
}

#[test]
fn screenshots_light() {
    screenshots("light", Theme::Light);
}
