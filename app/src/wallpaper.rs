//! Set as wallpaper and Restore previous wallpaper: which files are written, what is remembered of the desktop and what is deleted.
//! The desktop is behind `Desktop` (`win/wallpaper.rs`), so every rule runs against a fake one in tests.
//!
//! The wallpaper folder holds our own copies only: `picpic-<time>.png`, what we put on the desktop, and `previous-<time>-<n>.<ext>`,
//! what was there before. Names carry the time and a file that is there is never overwritten, so a change cannot replace what Restore needs.

use std::collections::HashSet;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;

use image::codecs::png::{CompressionType, FilterType, PngEncoder};
use image::{ImageEncoder, Rgb, RgbImage, RgbaImage};
use serde::{Deserialize, Serialize};

const OURS: &str = "picpic-";
const BACKUP: &str = "previous-";

pub type Result<T> = std::result::Result<T, String>;

/// The placements of the menu, with their `DESKTOP_WALLPAPER_POSITION` values.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Position {
    Center = 0,
    Tile = 1,
    Stretch = 2,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Monitor {
    pub id: String,
    /// Windows also lists unplugged monitors that had a picture of their own.
    pub attached: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Slideshow {
    /// Shell parsing names: one folder, or files of one folder. None at all for a slideshow that runs but could not be read.
    pub items: Vec<String>,
    pub options: i32,
    pub tick_ms: u32,
}

/// The desktop background of Windows.
pub trait Desktop {
    /// A `DESKTOP_WALLPAPER_POSITION` value, one for all monitors.
    fn position(&self) -> Result<i32>;
    fn set_position(&self, position: i32) -> Result<()>;
    /// The plain color behind and around pictures, as RGB.
    fn color(&self) -> Result<[u8; 3]>;
    fn monitors(&self) -> Result<Vec<Monitor>>;
    /// The picture of one monitor, or of all: None for a plain color, and for all also while they differ or a slideshow runs.
    fn picture(&self, monitor: Option<&str>) -> Result<Option<PathBuf>>;
    /// On one monitor, or on all. Ends a slideshow.
    fn set_picture(&self, monitor: Option<&str>, file: &Path) -> Result<()>;
    /// Shows the plain color instead of a picture.
    fn hide_picture(&self) -> Result<()>;
    fn slideshow(&self) -> Result<Option<Slideshow>>;
    fn start_slideshow(&self, slideshow: &Slideshow) -> Result<()>;
    /// The file Windows keeps of the picture it shows, for when the original is gone.
    fn cached_picture(&self) -> Option<PathBuf>;
}

/// The wallpaper as it was before our last change, kept as JSON in the settings.
#[derive(Debug, Serialize, Deserialize)]
struct Previous {
    position: i32,
    monitors: Vec<Shown>,
    slideshow: Option<Slideshow>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Shown {
    monitor: String,
    /// None for a plain color.
    file: Option<Kept>,
}

#[derive(Debug, Serialize, Deserialize)]
struct Kept {
    /// The file Windows showed.
    original: String,
    /// Its size and time then: a file rewritten since (Windows reuses some names) is not taken for the same picture.
    stamp: Option<(u64, u64)>,
    /// Name of our copy in the wallpaper folder.
    copy: Option<String>,
}

impl Kept {
    /// The file to show again, and whether it surely holds the same picture: the original while it is as it was, else our copy,
    /// else whatever the original holds now.
    fn source(&self, folder: &Path) -> Option<(PathBuf, bool)> {
        let original = PathBuf::from(&self.original);
        if self.stamp.is_some() && stamp(&original) == self.stamp {
            return Some((original, true));
        }
        let copy = self.copy.as_ref().map(|name| folder.join(name)).filter(|copy| copy.is_file());
        copy.map(|copy| (copy, true)).or_else(|| original.is_file().then_some((original, false)))
    }
}

/// What `restore` managed to put back.
#[derive(Debug, PartialEq, Eq)]
pub enum Restored {
    All,
    /// Something is gone, changed or could not be read: what was left is back.
    Part,
}

fn parse(remembered: &str) -> Option<Previous> {
    serde_json::from_str(remembered).ok()
}

/// Whether `remembered`, the value in the settings, holds a wallpaper to restore.
pub fn restorable(remembered: &str) -> bool {
    parse(remembered).is_some()
}

fn text<E: std::fmt::Display>(e: E) -> String {
    e.to_string()
}

/// For steps whose failure does not undo the operation.
fn log<T>(what: &str, result: Result<T>) -> Option<T> {
    result.map_err(|e| eprintln!("{what}: {e}")).ok()
}

fn stamp(path: &Path) -> Option<(u64, u64)> {
    let meta = std::fs::metadata(path).ok()?;
    let modified = meta.modified().ok()?.duration_since(UNIX_EPOCH).ok()?;
    Some((meta.len(), u64::try_from(modified.as_nanos()).ok()?))
}

/// Writes a file that is not there yet: a name that comes again (a clock set back) fails instead of replacing a picture.
fn write_new(file: &Path, bytes: &[u8]) -> Result<()> {
    std::fs::File::create_new(file).and_then(|mut f| f.write_all(bytes)).map_err(text)
}

fn lower(path: &Path) -> String {
    path.to_string_lossy().to_lowercase()
}

/// Whether `file` lies in the wallpaper folder.
fn in_folder(file: &Path, folder: &Path) -> bool {
    file.parent().is_some_and(|parent| lower(parent) == lower(folder))
}

/// The PNG put on the desktop. It is opaque: see-through parts take the desktop's plain color, where Windows would show black.
pub fn png(pixels: &RgbaImage, icc: Option<&[u8]>, color: [u8; 3]) -> Result<Vec<u8>> {
    let flat = RgbImage::from_fn(pixels.width(), pixels.height(), |x, y| {
        let [r, g, b, a] = pixels.get_pixel(x, y).0;
        let over = |c: u8, under: u8| ((u32::from(c) * u32::from(a) + u32::from(under) * (255 - u32::from(a)) + 127) / 255) as u8;
        Rgb([over(r, color[0]), over(g, color[1]), over(b, color[2])])
    });
    let mut out = Vec::new();
    let mut encoder = PngEncoder::new_with_quality(&mut out, CompressionType::Fast, FilterType::Adaptive);
    // Only an RGB profile (its data color space is at offset 16): a gray or CMYK one would not describe these pixels.
    if let Some(icc) = icc.filter(|icc| icc.get(16..20) == Some(b"RGB ")) {
        // The PNG encoder takes any profile.
        encoder.set_icc_profile(icc.to_vec()).map_err(text)?;
    }
    flat.write_with_encoder(encoder).map_err(text)?;
    Ok(out)
}

/// What the desktop shows now, without copies yet.
fn snapshot(desktop: &dyn Desktop, folder: &Path) -> Result<Previous> {
    let mut monitors = Vec::new();
    let mut ours = false;
    for monitor in desktop.monitors()?.into_iter().filter(|m| m.attached) {
        let file = desktop.picture(Some(&monitor.id))?.map(|path| {
            ours |= in_folder(&path, folder);
            Kept {
                stamp: stamp(&path),
                original: path.to_string_lossy().into_owned(),
                copy: None,
            }
        });
        monitors.push(Shown { monitor: monitor.id, file });
    }
    // The setup of a slideshow can outlive it: it runs only while no single picture is up, and never while ours is.
    let slideshow = if !ours && desktop.picture(None)?.is_none() { desktop.slideshow()? } else { None };
    Ok(Previous {
        position: desktop.position()?,
        monitors,
        slideshow,
    })
}

/// Copies the pictures that are not ours into the folder: an original can be moved, deleted or rewritten, as Windows does with its own.
fn back_up(previous: &mut Previous, desktop: &dyn Desktop, folder: &Path, now: u64) {
    let mut originals: Vec<String> = previous.monitors.iter().filter_map(|s| s.file.as_ref()).map(|k| k.original.clone()).collect();
    originals.sort();
    originals.dedup();
    let single = originals.len() == 1;
    for (n, original) in originals.iter().enumerate() {
        let path = Path::new(original);
        if in_folder(path, folder) {
            continue;
        }
        // The cache holds one picture: it stands for a missing original only when that was the only one.
        let source = if path.is_file() { Some(path.to_path_buf()) } else { desktop.cached_picture().filter(|_| single) };
        let copy = source.and_then(|source| log("cannot keep a copy of the wallpaper", copy_to(&source, path, folder, &format!("{BACKUP}{now}-{n}"))));
        for kept in previous.monitors.iter_mut().filter_map(|s| s.file.as_mut()).filter(|k| &k.original == original) {
            kept.copy.clone_from(&copy);
        }
    }
}

/// Copies `source` into the folder as `stem` with the extension of `original`, or of its content, and returns the name.
fn copy_to(source: &Path, original: &Path, folder: &Path, stem: &str) -> Result<String> {
    // Read and written, not `fs::copy`, which would carry over a read-only attribute and leave a file we cannot delete.
    let bytes = std::fs::read(source).map_err(text)?;
    let extension = match original.extension() {
        Some(extension) => extension.to_string_lossy().into_owned(),
        None => image::guess_format(&bytes).ok().and_then(|f| f.extensions_str().first()).unwrap_or(&"jpg").to_string(),
    };
    let name = format!("{stem}.{extension}");
    write_new(&folder.join(&name), &bytes)?;
    Ok(name)
}

/// Whether every monitor already shows exactly `picture`, placed at `position`: putting it there again is no change to remember.
fn already_shown(previous: &Previous, position: Position, folder: &Path, picture: &[u8]) -> bool {
    previous.position == position as i32
        && !previous.monitors.is_empty()
        && previous.monitors.iter().all(|shown| {
            shown.file.as_ref().is_some_and(|kept| {
                let file = Path::new(&kept.original);
                in_folder(file, folder) && std::fs::read(file).is_ok_and(|bytes| bytes == picture)
            })
        })
}

/// Deletes our files that neither the desktop nor `remembered` uses. Nothing is deleted when the desktop cannot be asked.
fn prune(desktop: &dyn Desktop, folder: &Path, remembered: Option<&Previous>) {
    let name = |file: &Path| file.file_name().map(|n| n.to_string_lossy().to_lowercase());
    let Ok(monitors) = desktop.monitors() else { return };
    let mut used = HashSet::new();
    for monitor in monitors {
        match desktop.picture(Some(&monitor.id)) {
            Ok(file) => used.extend(file.as_deref().and_then(name)),
            // An unplugged monitor may not answer at all.
            Err(_) if !monitor.attached => {}
            Err(_) => return,
        }
    }
    for kept in remembered.into_iter().flat_map(|p| &p.monitors).filter_map(|s| s.file.as_ref()) {
        used.extend(name(Path::new(&kept.original)));
        used.extend(kept.copy.as_ref().map(|c| c.to_lowercase()));
    }
    let Ok(entries) = std::fs::read_dir(folder) else { return };
    for file in entries.filter_map(|e| Some(e.ok()?.path())) {
        let Some(name) = name(&file) else { continue };
        if (name.starts_with(OURS) || name.starts_with(BACKUP))
            && !used.contains(&name)
            && let Err(e) = std::fs::remove_file(&file)
        {
            eprintln!("cannot delete the old wallpaper {name}: {e}");
        }
    }
}

/// Puts the PNG `picture` makes (from the desktop's plain color) on every monitor, and remembers what was there.
/// `remembered` is the settings value, `remember` stores a new one. `now` (milliseconds) makes the file names unique.
pub fn set(desktop: &dyn Desktop, folder: &Path, position: Position, now: u64, picture: impl FnOnce([u8; 3]) -> Result<Vec<u8>>, remembered: &str, remember: impl Fn(&str) -> Result<()>) -> Result<()> {
    let mut previous = snapshot(desktop, folder)?;
    let picture = picture(desktop.color()?)?;
    if already_shown(&previous, position, folder, &picture) {
        return Ok(());
    }
    std::fs::create_dir_all(folder).map_err(text)?;
    // Whether the settings hold `previous` by now: its files must then stay.
    let mut stored = false;
    let mut change = || {
        back_up(&mut previous, desktop, folder, now);
        let file = folder.join(format!("{OURS}{now}.png"));
        write_new(&file, &picture)?;
        // Before the desktop changes: a process that dies in between must not lose what was there.
        remember(&serde_json::to_string(&previous).map_err(text)?)?;
        stored = true;
        let shown = desktop.set_position(position as i32).and_then(|()| desktop.set_picture(None, &file));
        if shown.is_err() {
            log("cannot put the wallpaper position back", desktop.set_position(previous.position));
            stored = log("cannot put the remembered wallpaper back", remember(remembered)).is_none();
        }
        shown
    };
    let result = change();
    // Also after a failure: what was written for it is of no use.
    let keep = if stored { Some(previous) } else { parse(remembered) };
    prune(desktop, folder, keep.as_ref());
    result
}

/// Whether a slideshow cannot start because what it shows is gone. A name starting with `::` is a shell folder, not a path.
fn gone(slideshow: &Slideshow) -> bool {
    slideshow.items.iter().any(|item| !item.starts_with("::") && !Path::new(item).exists())
}

fn put_back(desktop: &dyn Desktop, folder: &Path, previous: &Previous) -> Result<Restored> {
    let mut outcome = Restored::All;
    match &previous.slideshow {
        None => {}
        // It could not be read: the pictures that were up instead.
        Some(slideshow) if slideshow.items.is_empty() => outcome = Restored::Part,
        Some(slideshow) => match desktop.set_position(previous.position).and_then(|()| desktop.start_slideshow(slideshow)) {
            Ok(()) => return Ok(Restored::All),
            // The same when what it shows is gone.
            Err(e) if gone(slideshow) => {
                eprintln!("cannot restart the wallpaper slideshow: {e}");
                outcome = Restored::Part;
            }
            Err(e) => return Err(e),
        },
    }
    let attached: HashSet<String> = desktop.monitors()?.into_iter().filter(|m| m.attached).map(|m| m.id).collect();
    let mut pictures = Vec::new();
    let mut had_pictures = false;
    for shown in &previous.monitors {
        let Some(kept) = &shown.file else { continue };
        had_pictures = true;
        let source = kept.source(folder);
        if !source.as_ref().is_some_and(|(_, same)| *same) {
            outcome = Restored::Part;
        }
        pictures.extend(source.map(|(file, _)| (shown.monitor.as_str(), file)));
    }
    if !had_pictures {
        desktop.set_position(previous.position)?;
        desktop.hide_picture()?;
        return Ok(outcome);
    }
    // Those of the plugged in monitors first.
    pictures.sort_by_key(|(monitor, _)| !attached.contains(*monitor));
    let Some((_, first)) = pictures.first() else { return Ok(Restored::Part) };
    desktop.set_position(previous.position)?;
    // Every monitor, one plugged in since included; then those that had another picture.
    desktop.set_picture(None, first)?;
    for (monitor, file) in &pictures {
        if file != first && attached.contains(*monitor) {
            desktop.set_picture(Some(monitor), file)?;
        }
    }
    Ok(outcome)
}

/// Puts back what `remembered` holds and forgets it: there is then nothing to restore. A failure keeps it, to try again.
pub fn restore(desktop: &dyn Desktop, folder: &Path, remembered: &str, remember: impl Fn(&str) -> Result<()>) -> Result<Restored> {
    let previous = parse(remembered).ok_or("no previous wallpaper is remembered")?;
    let outcome = put_back(desktop, folder, &previous)?;
    remember("")?;
    prune(desktop, folder, None);
    Ok(outcome)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    /// A desktop held in memory. A monitor without a picture shows the plain color.
    struct Fake {
        position: Cell<i32>,
        monitors: RefCell<Vec<(Monitor, Option<PathBuf>)>>,
        slideshow: RefCell<Option<Slideshow>>,
        running: Cell<bool>,
        cached: RefCell<Option<PathBuf>>,
        refuses: Cell<bool>,
    }

    impl Fake {
        fn new(pictures: &[Option<&Path>]) -> Self {
            let monitors = pictures.iter().enumerate().map(|(i, file)| (Monitor { id: format!("monitor{i}"), attached: true }, file.map(Path::to_path_buf))).collect();
            Self {
                // Fill.
                position: Cell::new(4),
                monitors: RefCell::new(monitors),
                slideshow: RefCell::default(),
                running: Cell::new(false),
                cached: RefCell::default(),
                refuses: Cell::new(false),
            }
        }

        fn shown(&self) -> Vec<Option<PathBuf>> {
            self.monitors.borrow().iter().map(|m| m.1.clone()).collect()
        }

        fn one(&self) -> PathBuf {
            self.shown()[0].clone().expect("a picture")
        }
    }

    impl Desktop for Fake {
        fn position(&self) -> Result<i32> {
            Ok(self.position.get())
        }

        fn set_position(&self, position: i32) -> Result<()> {
            self.position.set(position);
            Ok(())
        }

        fn color(&self) -> Result<[u8; 3]> {
            Ok([10, 20, 30])
        }

        fn monitors(&self) -> Result<Vec<Monitor>> {
            Ok(self.monitors.borrow().iter().map(|m| m.0.clone()).collect())
        }

        fn picture(&self, monitor: Option<&str>) -> Result<Option<PathBuf>> {
            if let Some(id) = monitor {
                return Ok(self.monitors.borrow().iter().find(|m| m.0.id == id).and_then(|m| m.1.clone()));
            }
            let shown = self.shown();
            Ok(shown.first().cloned().flatten().filter(|_| !self.running.get() && shown.iter().all(|s| s == &shown[0])))
        }

        fn set_picture(&self, monitor: Option<&str>, file: &Path) -> Result<()> {
            if self.refuses.get() {
                return Err("refused".into());
            }
            assert!(file.is_file(), "not a file: {}", file.display());
            self.running.set(false);
            for m in self.monitors.borrow_mut().iter_mut().filter(|m| monitor.is_none_or(|id| m.0.id == id)) {
                m.1 = Some(file.to_path_buf());
            }
            Ok(())
        }

        fn hide_picture(&self) -> Result<()> {
            for m in self.monitors.borrow_mut().iter_mut() {
                m.1 = None;
            }
            Ok(())
        }

        fn slideshow(&self) -> Result<Option<Slideshow>> {
            Ok(self.slideshow.borrow().clone())
        }

        fn start_slideshow(&self, slideshow: &Slideshow) -> Result<()> {
            if gone(slideshow) {
                return Err("no such folder".into());
            }
            *self.slideshow.borrow_mut() = Some(slideshow.clone());
            self.running.set(true);
            Ok(())
        }

        fn cached_picture(&self) -> Option<PathBuf> {
            self.cached.borrow().clone()
        }
    }

    /// The user's pictures, the wallpaper folder and the settings value.
    struct World {
        dir: tempfile::TempDir,
        remembered: RefCell<String>,
        now: Cell<u64>,
    }

    impl World {
        fn new() -> Self {
            Self {
                dir: tempfile::tempdir().expect("tempdir"),
                remembered: RefCell::default(),
                now: Cell::new(1000),
            }
        }

        fn folder(&self) -> PathBuf {
            self.dir.path().join("wallpaper")
        }

        fn file(&self, name: &str, content: &str) -> PathBuf {
            let path = self.dir.path().join(name);
            std::fs::write(&path, content).expect("write");
            path
        }

        fn set(&self, desktop: &Fake, position: Position, picture: &str) -> Result<()> {
            self.now.set(self.now.get() + 1);
            let remembered = self.remembered.borrow().clone();
            set(
                desktop,
                &self.folder(),
                position,
                self.now.get(),
                |_| Ok(picture.as_bytes().to_vec()),
                &remembered,
                |value| {
                    *self.remembered.borrow_mut() = value.to_string();
                    Ok(())
                },
            )
        }

        fn restore(&self, desktop: &Fake) -> Result<Restored> {
            let remembered = self.remembered.borrow().clone();
            restore(desktop, &self.folder(), &remembered, |value| {
                *self.remembered.borrow_mut() = value.to_string();
                Ok(())
            })
        }

        /// The wallpaper folder's files, by content.
        fn kept(&self) -> Vec<String> {
            let mut contents: Vec<String> = std::fs::read_dir(self.folder()).map(|d| d.filter_map(|e| std::fs::read_to_string(e.ok()?.path()).ok()).collect()).unwrap_or_default();
            contents.sort();
            contents
        }
    }

    fn content(file: &Path) -> String {
        std::fs::read_to_string(file).expect("read the picture")
    }

    #[test]
    fn set_shows_a_copy_and_restore_puts_the_picture_and_position_back() {
        let world = World::new();
        let own = world.file("own.jpg", "own");
        let desktop = Fake::new(&[Some(&own)]);
        assert!(!restorable(&world.remembered.borrow()));

        world.set(&desktop, Position::Tile, "first").unwrap();
        assert_eq!(desktop.position.get(), Position::Tile as i32);
        assert!(in_folder(&desktop.one(), &world.folder()));
        assert_eq!(content(&desktop.one()), "first");
        assert_eq!(world.kept(), ["first", "own"]);
        assert!(restorable(&world.remembered.borrow()));

        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        // The untouched original, not the copy.
        assert_eq!((desktop.one(), desktop.position.get()), (own, 4));
        assert!(!restorable(&world.remembered.borrow()));
        assert_eq!(world.kept(), Vec::<String>::new());
    }

    #[test]
    fn previous_is_the_one_before_the_last_change_and_only_two_files_stay() {
        let world = World::new();
        let own = world.file("own.jpg", "own");
        let desktop = Fake::new(&[Some(&own)]);
        world.set(&desktop, Position::Center, "first").unwrap();
        world.set(&desktop, Position::Stretch, "second").unwrap();
        assert_eq!(world.kept(), ["first", "second"]);
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        assert_eq!((content(&desktop.one()), desktop.position.get()), ("first".to_string(), Position::Center as i32));
        // The restored copy stays: it is on the desktop.
        assert_eq!(world.kept(), ["first"]);
        // And it is what the next change remembers.
        world.set(&desktop, Position::Tile, "third").unwrap();
        assert_eq!(world.kept(), ["first", "third"]);
    }

    #[test]
    fn the_same_picture_again_is_no_change() {
        let world = World::new();
        let own = world.file("own.jpg", "own");
        let desktop = Fake::new(&[Some(&own)]);
        world.set(&desktop, Position::Center, "first").unwrap();
        world.set(&desktop, Position::Center, "first").unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        assert_eq!(desktop.one(), own);
        // The same picture placed differently is one.
        world.set(&desktop, Position::Center, "first").unwrap();
        world.set(&desktop, Position::Tile, "first").unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        assert_eq!(desktop.position.get(), Position::Center as i32);
    }

    #[test]
    fn a_rewritten_or_deleted_original_comes_back_from_the_copy() {
        for change in [|p: &Path| std::fs::write(p, "rewritten").unwrap(), |p: &Path| std::fs::remove_file(p).unwrap()] {
            let world = World::new();
            let own = world.file("own.jpg", "own");
            let desktop = Fake::new(&[Some(&own)]);
            world.set(&desktop, Position::Center, "first").unwrap();
            change(&own);
            assert_eq!(world.restore(&desktop), Ok(Restored::All));
            assert!(in_folder(&desktop.one(), &world.folder()));
            assert_eq!(content(&desktop.one()), "own");
        }
    }

    #[test]
    fn a_missing_original_is_kept_from_the_cache_of_windows() {
        let world = World::new();
        let cached = world.file("TranscodedWallpaper", "cached");
        let desktop = Fake::new(&[Some(&world.dir.path().join("deleted.jpg"))]);
        *desktop.cached.borrow_mut() = Some(cached);
        world.set(&desktop, Position::Center, "first").unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        assert_eq!(content(&desktop.one()), "cached");
    }

    #[test]
    fn a_picture_that_is_gone_is_reported_and_forgotten() {
        let world = World::new();
        let desktop = Fake::new(&[Some(&world.dir.path().join("deleted.jpg"))]);
        world.set(&desktop, Position::Center, "first").unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::Part));
        // Nothing to show instead: the desktop keeps ours.
        assert_eq!((content(&desktop.one()), desktop.position.get()), ("first".to_string(), Position::Center as i32));
        assert!(!restorable(&world.remembered.borrow()));
    }

    #[test]
    fn a_plain_color_comes_back() {
        let world = World::new();
        let desktop = Fake::new(&[None, None]);
        world.set(&desktop, Position::Center, "first").unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        assert_eq!((desktop.shown(), desktop.position.get()), (vec![None, None], 4));
        assert_eq!(world.kept(), Vec::<String>::new());
    }

    #[test]
    fn each_monitor_gets_its_own_picture_back() {
        let world = World::new();
        let (left, right) = (world.file("left.jpg", "left"), world.file("right.jpg", "right"));
        let desktop = Fake::new(&[Some(&left), Some(&right)]);
        world.set(&desktop, Position::Center, "first").unwrap();
        assert_eq!(world.kept(), ["first", "left", "right"]);
        std::fs::remove_file(&right).unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        let shown: Vec<String> = desktop.shown().iter().map(|f| content(f.as_deref().unwrap())).collect();
        assert_eq!(shown, ["left", "right"]);
    }

    #[test]
    fn an_unplugged_monitor_is_left_alone() {
        let world = World::new();
        let (left, right) = (world.file("left.jpg", "left"), world.file("right.jpg", "right"));
        let desktop = Fake::new(&[Some(&left), Some(&right)]);
        world.set(&desktop, Position::Center, "first").unwrap();
        desktop.monitors.borrow_mut()[0].0.attached = false;
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        // The plugged in one's picture goes to all, the unplugged one is not addressed by itself.
        assert_eq!(desktop.shown(), [Some(right.clone()), Some(right)]);
    }

    #[test]
    fn a_slideshow_starts_again() {
        let world = World::new();
        let current = world.file("current.jpg", "current");
        let slideshow = Slideshow {
            items: vec![world.dir.path().to_string_lossy().into_owned()],
            options: 1,
            tick_ms: 60_000,
        };
        let desktop = Fake::new(&[Some(&current)]);
        desktop.start_slideshow(&slideshow).unwrap();
        world.set(&desktop, Position::Center, "first").unwrap();
        assert!(!desktop.running.get());
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        assert!(desktop.running.get());
        assert_eq!(desktop.slideshow.borrow().as_ref(), Some(&slideshow));
    }

    #[test]
    fn a_slideshow_whose_folder_is_gone_leaves_its_last_picture() {
        let world = World::new();
        let current = world.file("current.jpg", "current");
        let folder = world.dir.path().join("slides");
        std::fs::create_dir(&folder).unwrap();
        let desktop = Fake::new(&[Some(&current)]);
        desktop
            .start_slideshow(&Slideshow {
                items: vec![folder.to_string_lossy().into_owned()],
                options: 0,
                tick_ms: 60_000,
            })
            .unwrap();
        world.set(&desktop, Position::Center, "first").unwrap();
        std::fs::remove_dir(&folder).unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::Part));
        assert!(!desktop.running.get());
        assert_eq!(desktop.one(), current);
    }

    #[test]
    fn a_slideshow_that_was_set_up_but_is_not_running_is_not_started() {
        let world = World::new();
        let own = world.file("own.jpg", "own");
        let desktop = Fake::new(&[Some(&own)]);
        *desktop.slideshow.borrow_mut() = Some(Slideshow { items: Vec::new(), options: 0, tick_ms: 0 });
        // A single picture is up.
        world.set(&desktop, Position::Center, "first").unwrap();
        // Ours is up, on one of two monitors.
        desktop.monitors.borrow_mut().push((Monitor { id: "monitor1".into(), attached: true }, Some(own)));
        world.set(&desktop, Position::Center, "second").unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        assert!(!desktop.running.get());
    }

    #[test]
    fn a_refused_change_leaves_everything_as_it_was() {
        let world = World::new();
        let own = world.file("own.jpg", "own");
        let desktop = Fake::new(&[Some(&own)]);
        world.set(&desktop, Position::Center, "first").unwrap();
        let before = (desktop.one(), world.remembered.borrow().clone(), world.kept());
        desktop.refuses.set(true);
        assert_eq!(world.set(&desktop, Position::Tile, "second"), Err("refused".to_string()));
        assert_eq!((desktop.one(), world.remembered.borrow().clone(), world.kept()), before);
        assert_eq!(desktop.position.get(), Position::Center as i32);
        // And a refused restore can be tried again.
        assert_eq!(world.restore(&desktop), Err("refused".to_string()));
        desktop.refuses.set(false);
        assert_eq!(world.restore(&desktop), Ok(Restored::All));
        assert_eq!(desktop.one(), own);
    }

    #[test]
    fn a_rewritten_original_without_a_copy_is_reported() {
        let world = World::new();
        let own = world.file("own.jpg", "own");
        let desktop = Fake::new(&[Some(&own)]);
        world.set(&desktop, Position::Center, "first").unwrap();
        std::fs::remove_file(world.folder().join("previous-1001-0.jpg")).unwrap();
        std::fs::write(&own, "rewritten").unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::Part));
        assert_eq!(desktop.one(), own);
    }

    #[test]
    fn a_slideshow_that_could_not_be_read_is_reported() {
        let world = World::new();
        let current = world.file("current.jpg", "current");
        let desktop = Fake::new(&[Some(&current)]);
        desktop.start_slideshow(&Slideshow { items: Vec::new(), options: 0, tick_ms: 0 }).unwrap();
        world.set(&desktop, Position::Center, "first").unwrap();
        assert_eq!(world.restore(&desktop), Ok(Restored::Part));
        assert_eq!(desktop.one(), current);
    }

    #[test]
    fn the_new_memory_keeps_its_files_when_it_cannot_be_taken_back() {
        let world = World::new();
        let own = world.file("own.jpg", "own");
        let desktop = Fake::new(&[Some(&own)]);
        desktop.refuses.set(true);
        let stored = RefCell::new(String::new());
        // The settings take the new value, and then nothing more.
        let remember = |value: &str| {
            if !stored.borrow().is_empty() {
                return Err("registry".to_string());
            }
            *stored.borrow_mut() = value.to_string();
            Ok(())
        };
        assert!(set(&desktop, &world.folder(), Position::Center, 1, |_| Ok(b"first".to_vec()), "", remember).is_err());
        assert!(restorable(&stored.borrow()));
        assert_eq!(world.kept(), ["own"]);
    }

    #[test]
    fn a_name_that_comes_again_overwrites_nothing() {
        let world = World::new();
        let desktop = Fake::new(&[None]);
        world.set(&desktop, Position::Center, "first").unwrap();
        // The clock went back to the same millisecond.
        world.now.set(world.now.get() - 1);
        assert!(world.set(&desktop, Position::Tile, "second").is_err());
        assert_eq!(content(&desktop.one()), "first");
        assert_eq!(world.kept(), ["first"]);
    }

    #[test]
    fn a_folder_that_cannot_be_made_changes_nothing() {
        let world = World::new();
        let desktop = Fake::new(&[None]);
        std::fs::write(world.folder(), "in the way").unwrap();
        assert!(world.set(&desktop, Position::Center, "first").is_err());
        assert_eq!((desktop.shown(), desktop.position.get()), (vec![None], 4));
        assert!(!restorable(&world.remembered.borrow()));
    }

    #[test]
    fn nothing_to_restore_without_a_readable_memory() {
        for value in ["", "{}", "not json", r#"{"position":0}"#] {
            assert!(!restorable(value), "{value}");
        }
        let world = World::new();
        assert!(world.restore(&Fake::new(&[None])).is_err());
    }

    #[test]
    fn only_our_own_files_are_deleted() {
        let world = World::new();
        let desktop = Fake::new(&[None]);
        std::fs::create_dir(world.folder()).unwrap();
        for name in ["picpic-1.png", "previous-1-0.jpg", "notes.txt"] {
            std::fs::write(world.folder().join(name), name).unwrap();
        }
        world.set(&desktop, Position::Center, "first").unwrap();
        assert_eq!(world.kept(), ["first", "notes.txt"]);
    }

    #[test]
    fn a_copy_without_an_extension_is_named_after_its_content() {
        let world = World::new();
        let mut bytes = png(&RgbaImage::new(1, 1), None, [0; 3]).unwrap();
        let original = world.dir.path().join("TranscodedWallpaper");
        std::fs::write(&original, &bytes).unwrap();
        let name = copy_to(&original, &original, world.dir.path(), "previous-1-0").unwrap();
        assert_eq!(name, "previous-1-0.png");
        bytes.clear();
        std::fs::write(&original, &bytes).unwrap();
        assert_eq!(copy_to(&original, &original, world.dir.path(), "previous-1-1").unwrap(), "previous-1-1.jpg");
    }

    #[test]
    fn the_png_is_opaque_over_the_desktop_color() {
        let pixels = RgbaImage::from_fn(3, 1, |x, _| image::Rgba([[9, 9, 9, 0], [0, 0, 0, 128], [1, 2, 3, 255]][x as usize]));
        let bytes = png(&pixels, None, [200, 100, 50]).unwrap();
        let decoded = image::load_from_memory(&bytes).unwrap();
        assert!(!decoded.color().has_alpha());
        assert_eq!(decoded.to_rgb8().into_raw(), [200, 100, 50, 100, 50, 25, 1, 2, 3]);
    }
}
