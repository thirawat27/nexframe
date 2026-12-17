use std::time::Duration;

use smithay_client_toolkit::reexports::csd_frame::{
    CursorIcon, FrameAction, ResizeEdge, WindowManagerCapabilities, WindowState,
};

use crate::{
    buttons::ButtonKind,
    theme::{HEADER_SIZE, VISIBLE_BORDER_SIZE},
};

/// Time to register the next click as a double click.
///
/// The value is the same as the default in gtk4.
const DOUBLE_CLICK_DURATION: Duration = Duration::from_millis(400);

/// The state of the mouse input inside the decorations frame.
#[derive(Debug, Default)]
pub(crate) struct MouseState {
    pub location: Location,

    /// The surface local location inside the surface.
    position: (f64, f64),

    /// The instant of the last click.
    last_normal_click: Option<Duration>,
}

impl MouseState {
    /// The normal click on decorations frame was made.
    pub fn click(
        &mut self,
        timestamp: Duration,
        pressed: bool,
        resizable: bool,
        state: &WindowState,
        wm_capabilities: &WindowManagerCapabilities,
    ) -> Option<FrameAction> {
        let maximized = state.contains(WindowState::MAXIMIZED);
        let action = match self.location {
            Location::Top if resizable => FrameAction::Resize(ResizeEdge::Top),
            Location::TopLeft if resizable => FrameAction::Resize(ResizeEdge::TopLeft),
            Location::Left if resizable => FrameAction::Resize(ResizeEdge::Left),
            Location::BottomLeft if resizable => FrameAction::Resize(ResizeEdge::BottomLeft),
            Location::Bottom if resizable => FrameAction::Resize(ResizeEdge::Bottom),
            Location::BottomRight if resizable => FrameAction::Resize(ResizeEdge::BottomRight),
            Location::Right if resizable => FrameAction::Resize(ResizeEdge::Right),
            Location::TopRight if resizable => FrameAction::Resize(ResizeEdge::TopRight),
            Location::Button(ButtonKind::Close) if !pressed => FrameAction::Close,
            Location::Button(ButtonKind::Maximize) if !pressed && !maximized => {
                FrameAction::Maximize
            }
            Location::Button(ButtonKind::Maximize) if !pressed && maximized => {
                FrameAction::UnMaximize
            }
            Location::Button(ButtonKind::Minimize) if !pressed => FrameAction::Minimize,
            Location::Head
                if pressed && wm_capabilities.contains(WindowManagerCapabilities::MAXIMIZE) =>
            {
                // A double click ends here, so that a third one starts anew.
                match self.last_normal_click.take() {
                    Some(last) if timestamp.saturating_sub(last) < DOUBLE_CLICK_DURATION => {
                        if maximized {
                            FrameAction::UnMaximize
                        } else {
                            FrameAction::Maximize
                        }
                    }
                    _ => {
                        self.last_normal_click = Some(timestamp);
                        FrameAction::Move
                    }
                }
            }
            Location::Head if pressed => FrameAction::Move,
            _ => return None,
        };

        Some(action)
    }

    /// Alternative click on decorations frame was made.
    pub fn alternate_click(
        &mut self,
        pressed: bool,
        state: &WindowState,
        wm_capabilities: &WindowManagerCapabilities,
    ) -> Option<FrameAction> {
        // Invalidate the normal click.
        self.last_normal_click = None;

        // The header starts at the window, or at its visible border when that is drawn.
        let header_x = if state.contains(WindowState::MAXIMIZED) {
            0
        } else {
            VISIBLE_BORDER_SIZE as i32
        };

        match self.location {
            Location::Head | Location::Button(_)
                if pressed && wm_capabilities.contains(WindowManagerCapabilities::WINDOW_MENU) =>
            {
                Some(FrameAction::ShowMenu(
                    self.position.0 as i32 - header_x,
                    // We must offset it by header size for precise position.
                    self.position.1 as i32 - HEADER_SIZE as i32,
                ))
            }
            _ => None,
        }
    }

    /// The mouse moved inside the decorations frame.
    pub fn moved(&mut self, location: Location, x: f64, y: f64, resizable: bool) -> CursorIcon {
        self.location = location;
        self.position = (x, y);
        match self.location {
            _ if !resizable => CursorIcon::Default,
            Location::Top => CursorIcon::NResize,
            Location::TopRight => CursorIcon::NeResize,
            Location::Right => CursorIcon::EResize,
            Location::BottomRight => CursorIcon::SeResize,
            Location::Bottom => CursorIcon::SResize,
            Location::BottomLeft => CursorIcon::SwResize,
            Location::Left => CursorIcon::WResize,
            Location::TopLeft => CursorIcon::NwResize,
            _ => CursorIcon::Default,
        }
    }

    /// The mouse left the decorations frame. Returns whether it was over a button, which is then
    /// still drawn as such.
    pub fn left(&mut self) -> bool {
        // Reset only the location.
        let location = std::mem::take(&mut self.location);
        matches!(location, Location::Button(_))
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq, Default)]
pub enum Location {
    #[default]
    None,
    Head,
    Top,
    TopRight,
    Right,
    BottomRight,
    Bottom,
    BottomLeft,
    Left,
    TopLeft,
    Button(ButtonKind),
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used)]

    use super::*;

    fn press(mouse: &mut MouseState, millis: u64, state: WindowState) -> Option<FrameAction> {
        mouse.click(
            Duration::from_millis(millis),
            true,
            true,
            &state,
            &WindowManagerCapabilities::all(),
        )
    }

    /// The menu opens at the pointer: the header starts at the window, or with its border.
    #[test]
    fn the_window_menu_opens_where_the_click_was() {
        for (state, x) in [(WindowState::empty(), 99), (WindowState::MAXIMIZED, 100)] {
            let mut mouse = MouseState::default();
            mouse.moved(Location::Head, 100., 20., true);
            let action = mouse.alternate_click(true, &state, &WindowManagerCapabilities::all());
            let Some(FrameAction::ShowMenu(menu_x, menu_y)) = action else {
                panic!("{action:?}");
            };
            assert_eq!((menu_x, menu_y), (x, 20 - HEADER_SIZE as i32));
        }
    }

    #[test]
    fn a_third_click_is_not_another_double_click() {
        let mut mouse = MouseState::default();
        mouse.moved(Location::Head, 100., 20., true);
        let state = WindowState::empty();
        assert!(matches!(
            press(&mut mouse, 1000, state),
            Some(FrameAction::Move)
        ));
        assert!(matches!(
            press(&mut mouse, 1100, state),
            Some(FrameAction::Maximize)
        ));
        let state = WindowState::MAXIMIZED;
        assert!(matches!(
            press(&mut mouse, 1200, state),
            Some(FrameAction::Move)
        ));
        assert!(matches!(
            press(&mut mouse, 1300, state),
            Some(FrameAction::UnMaximize)
        ));
    }

    #[test]
    fn leaving_a_button_needs_a_redraw() {
        let mut mouse = MouseState::default();
        mouse.moved(Location::Button(ButtonKind::Close), 100., 20., true);
        assert!(mouse.left());
        assert_eq!(mouse.location, Location::None);
        mouse.moved(Location::Head, 100., 20., true);
        assert!(!mouse.left());
    }
}
