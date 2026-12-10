use tiny_skia::{Color, Pixmap};

#[cfg(feature = "title")]
mod config;
#[cfg(feature = "title")]
mod font_preference;
#[cfg(feature = "title")]
mod fonts;

#[cfg(feature = "title")]
mod skrifa_renderer;

#[cfg(not(feature = "title"))]
mod dumb;

#[derive(Debug)]
pub struct TitleText {
    #[cfg(feature = "title")]
    imp: skrifa_renderer::SkrifaTitleText,
    #[cfg(not(feature = "title"))]
    imp: dumb::DumbTitleText,
}

impl TitleText {
    pub fn new(color: Color) -> Option<Self> {
        #[cfg(feature = "title")]
        return Some(Self {
            imp: skrifa_renderer::SkrifaTitleText::new(color),
        });

        #[cfg(not(feature = "title"))]
        {
            let _ = color;
            return None;
        }
    }

    pub fn update_scale(&mut self, scale: u32) {
        self.imp.update_scale(scale)
    }

    pub fn update_title(&mut self, title: impl Into<String>) {
        self.imp.update_title(title)
    }

    pub fn update_color(&mut self, color: Color) {
        self.imp.update_color(color)
    }

    pub fn pixmap(&self) -> Option<&Pixmap> {
        self.imp.pixmap()
    }
}
