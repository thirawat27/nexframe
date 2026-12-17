//! The fonts a title is drawn with: the one from the desktop settings, and fonts found
//! through fontconfig for the characters it does not have.
use crate::title::font_preference::FontPreference;
use skrifa::{FontRef, MetadataProvider, Tag};
use std::{collections::HashSet, fmt, fs::File, io::Read, process::Command, sync::Arc};

const CANTARELL: &[u8] = include_bytes!("Cantarell-Regular.ttf");

/// Largest system font read; a larger one is not used.
const MAX_FONT_BYTES: u64 = 64 << 20;

/// Most `fc-match` runs for one frame. Programs put text they do not control in their
/// title (the name of a web page, say), and every run holds up drawing.
const MAX_LOOKUPS: usize = 16;

/// Most fonts kept in memory.
const MAX_FONTS: usize = 9;

/// Finds a font for a character: `lookup(preference, character)`.
type Lookup = fn(&FontPreference, char) -> Option<LoadedFont>;

/// A font file in memory.
pub(crate) struct LoadedFont {
    data: Arc<dyn AsRef<[u8]> + Send + Sync>,
    index: u32,
    /// The same font, at the weight the title is drawn with, for the shaper.
    shaping: harfrust::Font,
}

impl fmt::Debug for LoadedFont {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LoadedFont")
            .field("bytes", &(*self.data).as_ref().len())
            .field("index", &self.index)
            .finish()
    }
}

impl LoadedFont {
    fn new(
        data: Arc<dyn AsRef<[u8]> + Send + Sync>,
        index: u32,
        variations: &[(Tag, f32)],
    ) -> Option<Self> {
        FontRef::from_index((*data).as_ref(), index).ok()?;
        let shaping = harfrust::Font::new(Arc::clone(&data), index)?
            .instance_builder()
            .variations(variations)
            .build();
        Some(Self {
            data,
            index,
            shaping,
        })
    }

    pub(crate) fn font_ref(&self) -> FontRef<'_> {
        // `new` has parsed the same bytes.
        #[allow(clippy::unwrap_used)]
        FontRef::from_index((*self.data).as_ref(), self.index).unwrap()
    }

    pub(crate) fn shaping(&self) -> &harfrust::Font {
        &self.shaping
    }

    /// Whether the font can draw `c`. A font that has the character only as a bitmap (most
    /// colour emoji fonts) cannot.
    fn covers(&self, c: char) -> bool {
        let font = self.font_ref();
        font.charmap()
            .map(c)
            .is_some_and(|glyph| font.outline_glyphs().get(glyph).is_some())
    }
}

/// The title font and its fallbacks.
#[derive(Debug)]
pub(crate) struct Fonts {
    pref: FontPreference,
    /// The title font, then the fallbacks in the order they were needed.
    fonts: Vec<LoadedFont>,
    /// Characters no installed font can draw.
    missing: HashSet<char>,
    lookup: Lookup,
}

impl Fonts {
    /// The font of the desktop settings, or the built-in Cantarell if it cannot be read.
    pub(crate) fn system(pref: FontPreference) -> Self {
        let primary = fc_match(&pref, None);
        Self::new(pref, primary, |pref, c| fc_match(pref, Some(c)))
    }

    pub(crate) fn new(pref: FontPreference, primary: Option<LoadedFont>, lookup: Lookup) -> Self {
        Self {
            pref,
            fonts: vec![primary.unwrap_or_else(cantarell)],
            missing: HashSet::new(),
            lookup,
        }
    }

    #[cfg(test)]
    pub(crate) fn lookup(&self) -> Lookup {
        self.lookup
    }

    #[cfg(test)]
    pub(crate) fn is_missing(&self, c: char) -> bool {
        self.missing.contains(&c)
    }

    pub(crate) fn pref(&self) -> &FontPreference {
        &self.pref
    }

    pub(crate) fn get(&self, index: usize) -> &LoadedFont {
        &self.fonts[index]
    }

    /// The index of the font to draw each character of `text` with, loading fallback fonts
    /// as they are needed. Characters no font has stay with the title font, which draws its
    /// "missing character" box.
    pub(crate) fn assign(&mut self, text: &str) -> Vec<usize> {
        let mut lookups = 0;
        let mut previous = None;
        text.chars()
            .map(|c| {
                let font = match previous {
                    // A combining mark or joiner belongs to the character before it.
                    Some(font) if joins_previous(c) => font,
                    _ => self.font_for(c, &mut lookups),
                };
                previous = Some(font);
                font
            })
            .collect()
    }

    fn font_for(&mut self, c: char, lookups: &mut usize) -> usize {
        if let Some(index) = self.fonts.iter().position(|font| font.covers(c)) {
            return index;
        }
        // Spaces and invisible characters need no font of their own.
        if c.is_whitespace()
            || self.missing.contains(&c)
            || *lookups == MAX_LOOKUPS
            || self.fonts.len() == MAX_FONTS
        {
            return 0;
        }
        *lookups += 1;
        match (self.lookup)(&self.pref, c) {
            Some(font) if font.covers(c) => {
                self.fonts.push(font);
                self.fonts.len() - 1
            }
            // fontconfig answers with its best guess even if no font has the character.
            _ => {
                self.missing.insert(c);
                0
            }
        }
    }
}

/// Marks shared by many scripts (accents, variation selectors) and the two joiners.
fn joins_previous(c: char) -> bool {
    harfrust::unicode::script(c as u32) == harfrust::Script::INHERITED
}

/// The built-in font.
pub(crate) fn cantarell() -> LoadedFont {
    #[allow(clippy::unwrap_used)]
    LoadedFont::new(Arc::new(CANTARELL), 0, &[]).unwrap()
}

/// Ask fontconfig for the preferred font, or for the closest one to it that has `c`,
/// without linking to fontconfig.
fn fc_match(pref: &FontPreference, c: Option<char>) -> Option<LoadedFont> {
    let mut pattern = pref.name.clone();
    // fontconfig knows the words by themselves and without hyphens.
    for word in pref.style.iter().flat_map(|style| style.split(' ')) {
        pattern.push(':');
        pattern.push_str(&word.replace('-', ""));
    }
    if let Some(c) = c {
        // Titles are drawn from outlines in one colour.
        pattern.push_str(&format!(":charset={:x}:outline=true:color=false", c as u32));
    }
    let out = Command::new("fc-match")
        .arg("-f")
        .arg("%{index}:%{file}")
        .arg(&pattern)
        .output()
        .ok()?;
    let out = String::from_utf8(out.stdout).ok()?;
    let (index, path) = out.trim().split_once(':')?;
    // The upper half of the number is a named instance of a variable font.
    let index = index.parse::<u32>().ok()? & 0xffff;
    let data = read_font(File::open(path).ok()?)?;
    LoadedFont::new(Arc::new(data), index, pref.variations())
}

/// Read the whole font into memory. Unlike a memory map, a font file that is replaced or
/// truncated while the window is open (a font package update) cannot crash the program.
fn read_font(file: File) -> Option<Vec<u8>> {
    let mut data = Vec::new();
    file.take(MAX_FONT_BYTES + 1).read_to_end(&mut data).ok()?;
    (data.len() as u64 <= MAX_FONT_BYTES).then_some(data)
}
