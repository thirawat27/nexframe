use log::debug;
use smithay_client_toolkit::reexports::csd_frame::{WindowManagerCapabilities, WindowState};
use tiny_skia::{FillRule, PathBuilder, PixmapMut, Rect, Stroke, Transform};

use crate::{theme::ColorMap, Location, SkiaResult};

/// The size of the button on the header bar in logical points.
const BUTTON_SIZE: f32 = 24.;
const BUTTON_MARGIN: f32 = 5.;
const BUTTON_SPACING: f32 = 13.;

#[derive(Debug)]
pub(crate) struct Buttons {
    // Sorted by order vec of buttons for the left and right sides
    buttons_left: Vec<Button>,
    buttons_right: Vec<Button>,
    layout_config: Option<(String, String)>,
    /// The width and margin of the last `arrange`, to place buttons that come back.
    arrangement: Option<(u32, f32)>,
}

type ButtonLayout = (Vec<Button>, Vec<Button>);

impl Default for Buttons {
    fn default() -> Self {
        let (buttons_left, buttons_right) = Buttons::get_default_buttons_layout();

        Self {
            buttons_left,
            buttons_right,
            layout_config: None,
            arrangement: None,
        }
    }
}

impl Buttons {
    pub fn new(layout_config: Option<(String, String)>) -> Self {
        match Buttons::parse_button_layout(layout_config.clone()) {
            Some((buttons_left, buttons_right)) => Self {
                buttons_left,
                buttons_right,
                layout_config,
                arrangement: None,
            },
            _ => Self::default(),
        }
    }

    /// Rearrange the buttons with the new width.
    pub fn arrange(&mut self, width: u32, margin_h: f32) {
        self.arrangement = Some((width, margin_h));
        let mut left_x = BUTTON_MARGIN + margin_h;
        let mut right_x = width as f32 - BUTTON_MARGIN;

        for button in &mut self.buttons_left {
            button.offset = left_x;

            // Add the button size plus spacing
            left_x += BUTTON_SIZE + BUTTON_SPACING;
        }

        for button in &mut self.buttons_right {
            // Subtract the button size.
            right_x -= BUTTON_SIZE;

            // Update it
            button.offset = right_x;

            // Subtract spacing for the next button.
            right_x -= BUTTON_SPACING;
        }
    }

    /// Find the coordinate of the button.
    pub fn find_button(&self, x: f64, y: f64) -> Location {
        let x = x as f32;
        let y = y as f32;
        let buttons = self.buttons_left.iter().chain(self.buttons_right.iter());

        for button in buttons {
            if button.contains(x, y) {
                return Location::Button(button.kind);
            }
        }

        Location::Head
    }

    pub fn update_wm_capabilities(&mut self, wm_capabilites: WindowManagerCapabilities) {
        let supports_maximize = wm_capabilites.contains(WindowManagerCapabilities::MAXIMIZE);
        let supports_minimize = wm_capabilites.contains(WindowManagerCapabilities::MINIMIZE);

        self.update_buttons(supports_maximize, supports_minimize);
    }

    pub fn update_buttons(&mut self, supports_maximize: bool, supports_minimize: bool) {
        let is_supported = |button: &Button| match button.kind {
            ButtonKind::Close => true,
            ButtonKind::Maximize => supports_maximize,
            ButtonKind::Minimize => supports_minimize,
        };

        let (buttons_left, buttons_right) =
            Buttons::parse_button_layout(self.layout_config.clone())
                .unwrap_or_else(Buttons::get_default_buttons_layout);

        self.buttons_left = buttons_left.into_iter().filter(is_supported).collect();
        self.buttons_right = buttons_right.into_iter().filter(is_supported).collect();

        // The new buttons start at offset 0; put them where the window has them.
        if let Some((width, margin_h)) = self.arrangement {
            self.arrange(width, margin_h);
        }
    }

    pub fn right_buttons_start_x(&self) -> Option<f32> {
        self.buttons_right.last().map(|button| button.x())
    }

    pub fn left_buttons_end_x(&self) -> Option<f32> {
        self.buttons_left.last().map(|button| button.end_x())
    }

    #[allow(clippy::too_many_arguments)]
    pub fn draw(
        &self,
        start_x: f32,
        end_x: f32,
        scale: f32,
        colors: &ColorMap,
        mouse_location: Location,
        pixmap: &mut PixmapMut,
        resizable: bool,
        state: &WindowState,
    ) {
        let left_buttons_right_limit =
            self.right_buttons_start_x().unwrap_or(end_x).min(end_x) - BUTTON_SPACING;
        let buttons_left = self.buttons_left.iter().map(|x| (x, Side::Left));
        let buttons_right = self.buttons_right.iter().map(|x| (x, Side::Right));

        for (button, side) in buttons_left.chain(buttons_right) {
            let is_visible = button.x() > start_x && button.end_x() < end_x
                // If we have buttons from both sides and they overlap, prefer the right side
                && (side == Side::Right || button.end_x() < left_buttons_right_limit);

            if is_visible {
                button.draw(scale, colors, mouse_location, pixmap, resizable, state);
            }
        }
    }

    fn parse_button_layout(sides: Option<(String, String)>) -> Option<ButtonLayout> {
        let (left_side, right_side) = sides?;

        let buttons_left = Buttons::parse_button_layout_side(&left_side, Side::Left);
        let buttons_right = Buttons::parse_button_layout_side(&right_side, Side::Right);

        if buttons_left.is_empty() && buttons_right.is_empty() {
            debug!("No valid buttons found in configuration");
            return None;
        }

        Some((buttons_left, buttons_right))
    }

    fn parse_button_layout_side(config: &str, side: Side) -> Vec<Button> {
        // Ignore empty layouts
        if config.trim().is_empty() {
            return vec![];
        }

        let mut buttons: Vec<Button> = vec![];

        for button in config.split(',') {
            let button_kind = match button.trim() {
                "close" => ButtonKind::Close,
                "maximize" => ButtonKind::Maximize,
                "minimize" => ButtonKind::Minimize,
                "appmenu" => {
                    debug!("Ignoring \"appmenu\" button");
                    continue;
                }
                _ => {
                    debug!("Ignoring unknown button type: {button:?}");
                    continue;
                }
            };

            if buttons.iter().all(|button| button.kind != button_kind) {
                buttons.push(Button::new(button_kind));
            }
        }

        // For the right side, we need to revert the order
        if side == Side::Right {
            buttons.into_iter().rev().collect()
        } else {
            buttons
        }
    }

    fn get_default_buttons_layout() -> ButtonLayout {
        (
            vec![],
            vec![
                Button::new(ButtonKind::Close),
                Button::new(ButtonKind::Maximize),
                Button::new(ButtonKind::Minimize),
            ],
        )
    }
}

#[derive(Debug, Clone)]
pub(crate) struct Button {
    /// The button offset into the header bar canvas.
    offset: f32,
    /// The kind of the button.
    kind: ButtonKind,
}

impl Button {
    pub fn new(kind: ButtonKind) -> Self {
        Self { offset: 0., kind }
    }

    pub fn radius(&self) -> f32 {
        BUTTON_SIZE / 2.0
    }

    pub fn x(&self) -> f32 {
        self.offset
    }

    pub fn center_x(&self) -> f32 {
        self.offset + self.radius()
    }

    pub fn center_y(&self) -> f32 {
        BUTTON_MARGIN + self.radius()
    }

    pub fn end_x(&self) -> f32 {
        self.offset + BUTTON_SIZE
    }

    fn contains(&self, x: f32, y: f32) -> bool {
        x > self.offset
            && x < self.offset + BUTTON_SIZE
            && y > BUTTON_MARGIN
            && y < BUTTON_MARGIN + BUTTON_SIZE
    }

    pub fn draw(
        &self,
        scale: f32,
        colors: &ColorMap,
        mouse_location: Location,
        pixmap: &mut PixmapMut,
        resizable: bool,
        state: &WindowState,
    ) -> SkiaResult {
        let button_bg = if mouse_location == Location::Button(self.kind)
            && (resizable || self.kind != ButtonKind::Maximize)
        {
            colors.button_hover_paint()
        } else {
            colors.button_idle_paint()
        };

        // Convert to pixels.
        let x = self.center_x() * scale;
        let y = self.center_y() * scale;
        let radius = self.radius() * scale;

        // Draw the button background.
        let circle = PathBuilder::from_circle(x, y, radius)?;
        pixmap.fill_path(
            &circle,
            &button_bg,
            FillRule::Winding,
            Transform::identity(),
            None,
        );

        let mut button_icon_paint = colors.button_icon_paint();
        // Do AA only for diagonal lines.
        button_icon_paint.anti_alias = self.kind == ButtonKind::Close;

        // Draw the icon.
        match self.kind {
            ButtonKind::Close => {
                let x_icon = {
                    let size = 3.5 * scale;
                    let mut pb = PathBuilder::new();

                    {
                        let sx = x - size;
                        let sy = y - size;
                        let ex = x + size;
                        let ey = y + size;

                        pb.move_to(sx, sy);
                        pb.line_to(ex, ey);
                        pb.close();
                    }

                    {
                        let sx = x - size;
                        let sy = y + size;
                        let ex = x + size;
                        let ey = y - size;

                        pb.move_to(sx, sy);
                        pb.line_to(ex, ey);
                        pb.close();
                    }

                    pb.finish()?
                };

                pixmap.stroke_path(
                    &x_icon,
                    &button_icon_paint,
                    &Stroke {
                        width: 1.1 * scale,
                        ..Default::default()
                    },
                    Transform::identity(),
                    None,
                );
            }
            ButtonKind::Maximize => {
                let path2 = {
                    let size = 8.0 * scale;
                    let hsize = size / 2.0;
                    let mut pb = PathBuilder::new();

                    let x = x - hsize;
                    let y = y - hsize;
                    if state.contains(WindowState::MAXIMIZED) {
                        let offset = 2.0 * scale;
                        if let Some(rect) =
                            Rect::from_xywh(x, y + offset, size - offset, size - offset)
                        {
                            pb.push_rect(rect);
                            pb.move_to(rect.left() + offset, rect.top() - offset);
                            pb.line_to(rect.right() + offset, rect.top() - offset);
                            pb.line_to(rect.right() + offset, rect.bottom() - offset + 0.5);
                        }
                    } else if let Some(rect) = Rect::from_xywh(x, y, size, size) {
                        pb.push_rect(rect);
                    }

                    pb.finish()?
                };

                pixmap.stroke_path(
                    &path2,
                    &button_icon_paint,
                    &Stroke {
                        width: 1.0 * scale,
                        ..Default::default()
                    },
                    Transform::identity(),
                    None,
                );
            }
            ButtonKind::Minimize => {
                let len = 8.0 * scale;
                let hlen = len / 2.0;
                pixmap.fill_rect(
                    Rect::from_xywh(x - hlen, y + hlen, len, scale)?,
                    &button_icon_paint,
                    Transform::identity(),
                    None,
                );
            }
        }

        Some(())
    }
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum ButtonKind {
    Close,
    Maximize,
    Minimize,
}

#[derive(Debug, Copy, Clone, PartialEq, Eq)]
pub enum Side {
    Left,
    Right,
}

#[cfg(test)]
mod tests {
    use super::*;

    fn kinds(buttons: &[Button]) -> Vec<ButtonKind> {
        buttons.iter().map(|button| button.kind).collect()
    }

    fn layout(left: &str, right: &str) -> Buttons {
        Buttons::new(Some((left.into(), right.into())))
    }

    #[test]
    fn right_side_is_kept_from_the_edge_inwards() {
        let buttons = layout("", "minimize,maximize,close");
        assert!(buttons.buttons_left.is_empty());
        assert_eq!(
            kinds(&buttons.buttons_right),
            [
                ButtonKind::Close,
                ButtonKind::Maximize,
                ButtonKind::Minimize
            ]
        );
    }

    #[test]
    fn spaces_and_unknown_names_are_ignored() {
        let buttons = layout(" close , minimize\n", "appmenu,spacer");
        assert_eq!(
            kinds(&buttons.buttons_left),
            [ButtonKind::Close, ButtonKind::Minimize]
        );
        assert!(buttons.buttons_right.is_empty());
    }

    /// Pantheon and GNOME with an application menu have more than three names on a side.
    #[test]
    fn ignored_names_do_not_push_buttons_out() {
        let buttons = layout("", "appmenu,icon,minimize,maximize,close");
        assert_eq!(buttons.buttons_right.len(), 3);
        let buttons = layout("close,close,minimize,close", "");
        assert_eq!(
            kinds(&buttons.buttons_left),
            [ButtonKind::Close, ButtonKind::Minimize]
        );
    }

    #[test]
    fn a_layout_without_buttons_is_the_default_one() {
        for buttons in [layout("", " "), layout("appmenu", ""), Buttons::new(None)] {
            assert!(buttons.buttons_left.is_empty());
            assert_eq!(buttons.buttons_right.len(), 3);
        }
    }

    #[test]
    fn unsupported_buttons_are_removed_and_come_back() {
        let mut buttons = layout("", "minimize,maximize,close");
        buttons.update_wm_capabilities(WindowManagerCapabilities::empty());
        assert_eq!(kinds(&buttons.buttons_right), [ButtonKind::Close]);
        buttons.update_wm_capabilities(WindowManagerCapabilities::all());
        assert_eq!(buttons.buttons_right.len(), 3);
    }

    /// The compositor can change what it supports at any time, without resizing the window.
    #[test]
    fn buttons_keep_their_place_when_capabilities_change() {
        let mut buttons = layout("", "minimize,maximize,close");
        buttons.arrange(400, 1.);
        let start = buttons.right_buttons_start_x();
        buttons.update_wm_capabilities(WindowManagerCapabilities::all());
        assert_eq!(buttons.right_buttons_start_x(), start);
        let y = f64::from(BUTTON_MARGIN + BUTTON_SIZE / 2.);
        let close = &buttons.buttons_right[0];
        assert_eq!(
            buttons.find_button(f64::from(close.center_x()), y),
            Location::Button(ButtonKind::Close)
        );
        assert!(close.x() > 300.);
    }

    #[test]
    fn clicks_find_the_arranged_buttons() {
        let mut buttons = layout("close", "minimize");
        buttons.arrange(400, 1.);
        let y = f64::from(BUTTON_MARGIN + BUTTON_SIZE / 2.);
        for button in buttons.buttons_left.iter().chain(&buttons.buttons_right) {
            assert_eq!(
                buttons.find_button(f64::from(button.center_x()), y),
                Location::Button(button.kind)
            );
        }
        assert_eq!(buttons.find_button(200., y), Location::Head);
        assert_eq!(buttons.left_buttons_end_x(), Some(30.));
        assert_eq!(buttons.right_buttons_start_x(), Some(371.));
    }
}
