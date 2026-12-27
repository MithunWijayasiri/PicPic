//! What the title bar does at a point, in logical px of the client area: the app's buttons, the window's, or a drag area.
//! The buttons come from the real layout (`MainWindow.bar-buttons`), so none has coordinates kept by hand.

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub width: f32,
    pub height: f32,
}

impl Rect {
    fn contains(&self, x: f32, y: f32) -> bool {
        x >= self.x && x < self.x + self.width && y >= self.y && y < self.y + self.height
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Area {
    /// The app handles the pointer: below the bar, or one of its buttons.
    Client,
    /// Drags the window, maximizes on a double-click, opens the system menu on a right-click.
    Drag,
    Minimize,
    Maximize,
    Close,
}

/// The three caption buttons share `captions_width` at the right end of the bar and win over `buttons`.
pub fn area(x: f32, y: f32, window_width: f32, bar_height: f32, captions_width: f32, buttons: &[Rect]) -> Area {
    if y >= bar_height {
        return Area::Client;
    }
    let from_right = window_width - x;
    let caption = captions_width / 3.0;
    if from_right <= caption {
        Area::Close
    } else if from_right <= 2.0 * caption {
        Area::Maximize
    } else if from_right <= captions_width {
        Area::Minimize
    } else if buttons.iter().any(|b| b.contains(x, y)) {
        Area::Client
    } else {
        Area::Drag
    }
}

#[cfg(test)]
mod tests {
    use super::{Area, Rect, area};

    const BUTTONS: [Rect; 2] = [Rect { x: 6.0, y: 6.0, width: 36.0, height: 36.0 }, Rect { x: 300.0, y: 6.0, width: 36.0, height: 36.0 }];

    fn at(x: f32, y: f32) -> Area {
        area(x, y, 1000.0, 48.0, 138.0, &BUTTONS)
    }

    #[test]
    fn buttons_take_the_pointer_up_to_their_edges() {
        for (x, y) in [(6.0, 6.0), (24.0, 24.0), (41.9, 41.9), (300.0, 24.0), (335.9, 24.0)] {
            assert_eq!(at(x, y), Area::Client, "({x}, {y})");
        }
    }

    #[test]
    fn everything_else_in_the_bar_drags() {
        // Around the first button, between the two (where the name and the percentage are), before the caption buttons.
        for (x, y) in [(5.9, 24.0), (42.0, 24.0), (24.0, 5.9), (24.0, 42.0), (150.0, 24.0), (336.0, 24.0), (861.0, 0.0)] {
            assert_eq!(at(x, y), Area::Drag, "({x}, {y})");
        }
    }

    #[test]
    fn caption_buttons_sit_at_the_right() {
        assert_eq!(at(862.0, 24.0), Area::Minimize);
        assert_eq!(at(908.0, 24.0), Area::Maximize);
        assert_eq!(at(954.0, 24.0), Area::Close);
        assert_eq!(at(999.0, 0.0), Area::Close);
    }

    #[test]
    fn below_the_bar_is_the_app() {
        assert_eq!(at(150.0, 48.0), Area::Client);
        assert_eq!(at(999.0, 48.0), Area::Client);
    }

    #[test]
    fn no_buttons_leaves_the_whole_bar_to_the_window() {
        assert_eq!(area(24.0, 24.0, 1000.0, 48.0, 138.0, &[]), Area::Drag);
    }
}
