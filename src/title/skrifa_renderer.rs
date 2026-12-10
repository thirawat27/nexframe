//! Title renderer using skrifa, with text shaped by harfrust.
//!
//! Requires no dynamically linked dependencies.
//!
//! Characters the title font does not have are drawn with another installed font. Can
//! fallback to an embedded Cantarell-Regular.ttf font (SIL Open Font Licence v1.1) if the
//! system font doesn't work.
use crate::title::{config, fonts::Fonts};
use harfrust::{Buffer, Direction, Script, ShapeOptions, ShaperFont};
use skrifa::{
    instance::{LocationRef, Size},
    outline::{DrawSettings, HintingInstance, HintingOptions, OutlinePen},
    GlyphId, MetadataProvider,
};
use std::ops::Range;
use tiny_skia::{Color, FillRule, Paint, Pixmap, Transform};
use unicode_bidi::BidiInfo;

#[derive(Debug)]
pub struct SkrifaTitleText {
    title: String,
    fonts: Fonts,
    original_px_size: f32,
    px_size: f32,
    color: Color,
    pixmap: Option<Pixmap>,
}

/// A piece of the title that is shaped in one go: one font, script and direction.
#[derive(Debug, PartialEq)]
struct Run {
    range: Range<usize>,
    font: usize,
    script: Script,
    rtl: bool,
}

/// A glyph and where it goes, in pixels from the start of the title's baseline (y up).
#[derive(Debug, Clone, Copy, PartialEq)]
struct PlacedGlyph {
    font: usize,
    id: GlyphId,
    x: f32,
    y: f32,
}

impl SkrifaTitleText {
    pub fn new(color: Color) -> Self {
        let font_pref = config::titlebar_font().unwrap_or_default();

        // Convert point size to pixel size.
        // 1pt = 1/72in, 1px = 1/96in, so px = pt * (96/72)
        let px_size = font_pref.pt_size * (96.0 / 72.0);

        Self {
            title: <_>::default(),
            fonts: Fonts::system(font_pref),
            original_px_size: px_size,
            px_size,
            color,
            pixmap: None,
        }
    }

    pub fn update_scale(&mut self, scale: u32) {
        let new_size = self.original_px_size * scale as f32;
        if (self.px_size - new_size).abs() > f32::EPSILON {
            self.px_size = new_size;
            self.pixmap = self.render();
        }
    }

    pub fn update_title(&mut self, title: impl Into<String>) {
        let new_title = title.into();
        if new_title != self.title {
            self.title = new_title;
            self.pixmap = self.render();
        }
    }

    pub fn update_color(&mut self, color: Color) {
        if color != self.color {
            self.color = color;
            self.pixmap = self.render();
        }
    }

    pub fn pixmap(&self) -> Option<&Pixmap> {
        self.pixmap.as_ref()
    }

    /// Render returning the new `Pixmap`.
    fn render(&mut self) -> Option<Pixmap> {
        let title: String = self.title.chars().filter(|c| !c.is_control()).collect();
        if title.is_empty() {
            return None;
        }

        let runs = split_runs(&title, &self.fonts.assign(&title));
        let (glyphs, width) = self.shape(&title, &runs);

        let size = Size::new(self.px_size);
        let mut used: Vec<usize> = glyphs.iter().map(|glyph| glyph.font).collect();
        used.sort_unstable();
        used.dedup();

        // The line has the height of the title font, whatever else is drawn in it.
        let (mut ascent, mut descent) = {
            let font = self.fonts.get(0).font_ref();
            let location = font
                .axes()
                .location(self.fonts.pref().variations().iter().copied());
            let metrics = font.metrics(size, LocationRef::from(&location));
            (metrics.ascent, metrics.descent)
        };

        // Collect paths
        let mut paths: Vec<(tiny_skia::Path, f32, f32)> = Vec::new();
        for &index in &used {
            let font = self.fonts.get(index).font_ref();
            let location = font
                .axes()
                .location(self.fonts.pref().variations().iter().copied());
            let location = LocationRef::from(&location);

            // Create a hinting instance for better glyph quality at small sizes.
            // Falls back to unhinted rendering if the font doesn't support hinting.
            let outlines = font.outline_glyphs();
            let hinting =
                HintingInstance::new(&outlines, size, location, HintingOptions::default()).ok();

            for glyph in glyphs.iter().filter(|glyph| glyph.font == index) {
                let mut pb = tiny_skia::PathBuilder::new();
                let mut pen = PathPen(&mut pb);

                if let Some(outline) = outlines.get(glyph.id) {
                    let settings = match &hinting {
                        Some(h) => DrawSettings::from(h),
                        None => DrawSettings::unhinted(size, location),
                    };
                    let _ = outline.draw(settings, &mut pen);
                }

                if let Some(path) = pb.finish() {
                    paths.push((path, glyph.x, glyph.y));
                }
            }
        }

        if paths.is_empty() {
            return None;
        }

        // Make room for what is taller than the title font, such as stacked Thai marks. The
        // same room is added on both sides, so that the baseline stays where it is.
        let overflow = paths.iter().fold(0.0_f32, |overflow, (path, _, y)| {
            let bounds = path.bounds();
            overflow
                .max(*y - bounds.top() - ascent)
                .max(descent - (*y - bounds.bottom()))
        });
        let overflow = overflow.ceil();
        ascent += overflow;
        descent -= overflow;

        // Calculate bounding box
        let total_width = width.ceil() as u32;
        let total_height = (ascent - descent).ceil() as u32;

        if total_width == 0 || total_height == 0 {
            return None;
        }

        // Render using tiny-skia
        let mut pixmap = Pixmap::new(total_width, total_height)?;
        let mut paint = Paint::default();
        paint.set_color(self.color);
        paint.anti_alias = true;

        for (path, x, y) in &paths {
            let transform = Transform::from_translate(*x, ascent - *y);
            pixmap.fill_path(path, &paint, FillRule::Winding, transform, None);
        }

        Some(pixmap)
    }

    /// Place the glyphs of `runs`, which are in the order they are drawn in, and return them
    /// with the width of the whole title.
    fn shape(&self, title: &str, runs: &[Run]) -> (Vec<PlacedGlyph>, f32) {
        let mut glyphs = Vec::new();
        let mut caret = 0.0_f32;

        for run in runs {
            let font = self.fonts.get(run.font).shaping();
            let mut buffer = Buffer::new();
            buffer.set_pre_context(&title[..run.range.start]);
            buffer.push_str(&title[run.range.clone()]);
            buffer.set_post_context(&title[run.range.end..]);
            buffer.set_script(Some(run.script));
            buffer.set_direction(if run.rtl {
                Direction::RightToLeft
            } else {
                Direction::LeftToRight
            });
            if let Err(err) =
                harfrust::shape(&ShaperFont::new(font), &mut buffer, ShapeOptions::new())
            {
                log::warn!("Failed to shape a part of the title: {err:?}");
                continue;
            }

            // Shaped in font units.
            let scale = self.px_size / f32::from(font.units_per_em().max(1));
            for (info, pos) in buffer.glyph_infos().iter().zip(buffer.glyph_positions()) {
                glyphs.push(PlacedGlyph {
                    font: run.font,
                    id: GlyphId::new(info.glyph_id),
                    x: caret + pos.x_offset as f32 * scale,
                    y: pos.y_offset as f32 * scale,
                });
                caret += pos.x_advance as f32 * scale;
            }
        }

        (glyphs, caret)
    }
}

/// Split `title` where the font (one per character in `fonts`), script or direction changes.
/// The runs are in the order they are drawn in, left to right.
fn split_runs(title: &str, fonts: &[usize]) -> Vec<Run> {
    let scripts = resolve_scripts(title);
    let chars: Vec<(usize, usize, Script)> = title
        .char_indices()
        .zip(fonts)
        .zip(scripts)
        .map(|(((start, _), &font), script)| (start, font, script))
        .collect();

    let mut runs = Vec::new();
    let bidi = BidiInfo::new(title, None);
    for paragraph in &bidi.paragraphs {
        let (levels, level_runs) = bidi.visual_runs(paragraph, paragraph.range.clone());
        for level_run in level_runs {
            let rtl = levels[level_run.start].is_rtl();
            let mut pieces: Vec<Run> = Vec::new();
            for &(start, font, script) in &chars {
                if !level_run.contains(&start) {
                    continue;
                }
                match pieces.last_mut() {
                    Some(last) if last.font == font && last.script == script => {}
                    last => {
                        if let Some(last) = last {
                            last.range.end = start;
                        }
                        pieces.push(Run {
                            range: start..level_run.end,
                            font,
                            script,
                            rtl,
                        });
                    }
                }
            }
            if rtl {
                pieces.reverse();
            }
            runs.extend(pieces);
        }
    }
    runs
}

/// The script of each character. Spaces, digits and punctuation take that of the text before
/// them, or of the text after them at the start of the title.
fn resolve_scripts(title: &str) -> Vec<Script> {
    let own = |c: char| match harfrust::unicode::script(c as u32) {
        Script::COMMON | Script::INHERITED | Script::UNKNOWN => None,
        script => Some(script),
    };
    let mut current = title.chars().find_map(own).unwrap_or(Script::LATIN);
    title
        .chars()
        .map(|c| {
            current = own(c).unwrap_or(current);
            current
        })
        .collect()
}

/// A pen that draws skrifa glyph outlines into a `tiny_skia::PathBuilder`.
struct PathPen<'a>(&'a mut tiny_skia::PathBuilder);

impl OutlinePen for PathPen<'_> {
    fn move_to(&mut self, x: f32, y: f32) {
        self.0.move_to(x, -y);
    }

    fn line_to(&mut self, x: f32, y: f32) {
        self.0.line_to(x, -y);
    }

    fn quad_to(&mut self, cx0: f32, cy0: f32, x: f32, y: f32) {
        self.0.quad_to(cx0, -cy0, x, -y);
    }

    fn curve_to(&mut self, cx0: f32, cy0: f32, cx1: f32, cy1: f32, x: f32, y: f32) {
        self.0.cubic_to(cx0, -cy0, cx1, -cy1, x, -y);
    }

    fn close(&mut self) {
        self.0.close();
    }
}

#[cfg(test)]
mod tests {
    #![allow(clippy::unwrap_used, clippy::expect_used)]

    use super::*;

    use crate::title::{
        font_preference::FontPreference,
        fonts::{cantarell, Fonts},
    };

    fn renderer(fonts: Fonts, title: &str) -> SkrifaTitleText {
        let mut renderer = SkrifaTitleText {
            title: String::new(),
            fonts,
            original_px_size: 13.3,
            px_size: 13.3,
            color: Color::BLACK,
            pixmap: None,
        };
        renderer.update_title(title);
        renderer
    }

    /// Helper to create a renderer using only the bundled Cantarell font.
    fn new_renderer() -> SkrifaTitleText {
        renderer(only_cantarell(), "Hello")
    }

    fn only_cantarell() -> Fonts {
        Fonts::new(FontPreference::default(), None, |_, _| None)
    }

    /// The built-in font for the title, and the installed fonts for what it does not have.
    fn cantarell_and_system() -> Fonts {
        let system = Fonts::system(FontPreference::default());
        Fonts::new(
            FontPreference::default(),
            Some(cantarell()),
            system.lookup(),
        )
    }

    fn placed(renderer: &mut SkrifaTitleText) -> Vec<PlacedGlyph> {
        let title = renderer.title.clone();
        let runs = split_runs(&title, &renderer.fonts.assign(&title));
        renderer.shape(&title, &runs).0
    }

    #[test]
    fn renders_non_empty_pixmap() {
        let renderer = new_renderer();
        let pixmap = renderer.pixmap().expect("should produce a pixmap");
        assert!(pixmap.width() > 0);
        assert!(pixmap.height() > 0);
    }

    #[test]
    fn renders_pixels_with_coverage() {
        let renderer = new_renderer();
        let pixmap = renderer.pixmap().expect("should produce a pixmap");
        // At least some pixels should have non-zero alpha (i.e. glyphs were drawn)
        let has_visible = pixmap.pixels().iter().any(|px| px.alpha() > 0);
        assert!(has_visible, "rendered text should have visible pixels");
    }

    #[test]
    fn empty_title_returns_none() {
        let mut renderer = new_renderer();
        renderer.update_title("");
        assert!(renderer.pixmap().is_none());
    }

    #[test]
    fn update_scale_changes_size() {
        let mut renderer = new_renderer();
        let w1 = renderer.pixmap().expect("pixmap").width();
        renderer.update_scale(2);
        let w2 = renderer.pixmap().expect("pixmap after scale").width();
        assert!(w2 > w1, "scaled text should be wider");
    }

    #[test]
    fn update_color_rerenders() {
        let mut renderer = new_renderer();
        let old_pixels: Vec<_> = renderer.pixmap().unwrap().pixels().to_vec();
        renderer.update_color(Color::from_rgba8(255, 0, 0, 255));
        let new_pixels: Vec<_> = renderer.pixmap().unwrap().pixels().to_vec();
        assert_ne!(
            old_pixels, new_pixels,
            "color change should produce different pixels"
        );
    }

    #[test]
    fn bundled_font_has_metrics() {
        let font = cantarell();
        let metrics = font
            .font_ref()
            .metrics(Size::new(16.0), LocationRef::default());
        assert!(metrics.units_per_em > 0);
        assert!(metrics.ascent > 0.0);
    }

    #[test]
    fn title_without_any_font_for_it_is_still_drawn() {
        let mut renderer = renderer(only_cantarell(), "ไทย");
        assert!(renderer.pixmap().is_some());
        let glyphs = placed(&mut renderer);
        assert_eq!(glyphs.len(), 3);
        assert!(glyphs.iter().all(|glyph| glyph.id == GlyphId::NOTDEF));
    }

    #[test]
    fn control_characters_are_not_drawn() {
        let with = renderer(only_cantarell(), "He\nl\u{7}lo");
        let without = new_renderer();
        assert_eq!(with.pixmap(), without.pixmap());
    }

    #[test]
    fn scripts_are_resolved() {
        assert_eq!(
            resolve_scripts("1aก ข-b"),
            [
                Script::LATIN,
                Script::LATIN,
                Script::THAI,
                Script::THAI,
                Script::THAI,
                Script::THAI,
                Script::LATIN
            ]
        );
        assert_eq!(resolve_scripts("12"), [Script::LATIN; 2]);
    }

    #[test]
    fn runs_split_on_font_and_script() {
        let title = "abกข";
        let run = |range, font, script| Run {
            range,
            font,
            script,
            rtl: false,
        };
        assert_eq!(
            split_runs(title, &[0, 1, 1, 1]),
            [
                run(0..1, 0, Script::LATIN),
                run(1..2, 1, Script::LATIN),
                run(2..8, 1, Script::THAI)
            ]
        );
    }

    #[test]
    fn right_to_left_runs_are_in_visual_order() {
        // Hebrew, then a number, then Hebrew: drawn from the last word to the first.
        let title = "אב 12 גד";
        let runs = split_runs(title, &[0; 8]);
        let pieces: Vec<_> = runs
            .iter()
            .map(|run| (title[run.range.clone()].trim(), run.rtl))
            .collect();
        assert_eq!(pieces, [("גד", true), ("12", false), ("אב", true)]);
    }

    #[test]
    #[ignore = "needs fontconfig and a Thai font"]
    fn thai_is_drawn_with_an_installed_font() {
        let mut renderer = renderer(cantarell_and_system(), "nexframe สวัสดี");
        let glyphs = placed(&mut renderer);
        assert!(glyphs.iter().all(|glyph| glyph.id != GlyphId::NOTDEF));
        // Latin stays with the title font.
        assert!(glyphs[..8].iter().all(|glyph| glyph.font == 0));
        assert!(glyphs[9..].iter().all(|glyph| glyph.font == 1));
    }

    #[test]
    #[ignore = "needs fontconfig and a Thai font"]
    fn thai_tone_marks_are_raised_above_vowels() {
        let shape = |title: &str| {
            let mut renderer = renderer(cantarell_and_system(), title);
            *placed(&mut renderer).last().unwrap()
        };
        let alone = shape("ท่");
        let above_vowel = shape("ที่");
        assert!(
            alone.id != above_vowel.id || alone.y != above_vowel.y,
            "the tone mark is drawn over the vowel"
        );
    }

    #[test]
    #[ignore = "needs fontconfig and a Thai font"]
    fn stacked_thai_marks_are_not_cut_off() {
        for title in ["ที่", "น้ำ", "ปั๊ม", "ญู", "Ế"] {
            let mut renderer = renderer(cantarell_and_system(), title);
            renderer.update_scale(4);
            let pixmap = renderer.pixmap().unwrap();
            let width = pixmap.width() as usize;
            let rows: Vec<_> = pixmap.pixels().chunks(width).collect();
            for row in [rows[0], rows[rows.len() - 1]] {
                let solid = row.iter().filter(|px| px.alpha() == 255).count();
                assert_eq!(solid, 0, "{title} touches the edge");
            }
        }
    }

    #[test]
    #[ignore = "needs fontconfig"]
    fn a_character_no_font_has_is_looked_up_once() {
        let mut fonts = cantarell_and_system();
        assert_eq!(fonts.assign("a\u{10FFFD}"), [0, 0]);
        assert!(fonts.is_missing('\u{10FFFD}'));
    }
}
