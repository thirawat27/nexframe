# Changelog

## 0.1.5

- The window menu opens at the pointer; it opened 43 points to the left of it. Still so in
  sctk-adwaita.
- A button does not stay highlighted when the pointer leaves the title bar from it.
- A third quick click on the title bar no longer undoes the double click before it.
- A title font whose name ends in a word that is not a style, such as `Noto Serif 11` or
  `Ubuntu Sans 11`, is found; that word was taken for the style. `Bold Italic` and `Semi-Bold`
  are understood too.
- Names in the desktop's button layout that nexframe has no button for no longer push others
  out: `appmenu,minimize,maximize,close` lost its close button. They are logged as debug
  messages, not as warnings (sctk-adwaita #66, #72).
- tiny-skia 0.12. `theme::Color` is its `Color`, so code that passes a colour made with tiny-skia
  0.11 has to update too. winit does not.

## 0.1.4

- The buttons keep their place when the compositor changes what it supports
  (`update_wm_capabilities`) without resizing the window; they were all drawn, and clicked, at
  the left edge until the next resize. winit 0.30 does not call it.
- A title font size with a fraction, such as `Cantarell Bold 10.5`, is read as a size; the
  title was drawn with the wrong font at 10 points.

## 0.1.3

- Titles in Thai, Chinese, Japanese, Korean, Arabic, Hebrew and other scripts the title font
  does not have are drawn with another installed font instead of empty boxes. Emoji are drawn in
  the title's colour if a font has them as outlines.
- The title is shaped with harfrust and ordered with unicode-bidi: Thai vowels and tone marks
  stack, Arabic letters join, and right-to-left text runs the right way. Latin text gets the
  kerning of its font.
- A title font in the second or a later place of a font collection (`.ttc`) is used; it was
  always the first.
- From sctk-adwaita 0.11: spaces in the desktop's button layout are ignored, and the shadow
  code no longer panics if it cannot allocate.

## 0.1.2

- One line in `[patch.crates-io]` puts nexframe under winit 0.30 (and egui/eframe, bevy):
  the forwarding shim `shim/sctk-adwaita` is used straight from this git repository. It has
  winit's feature names (`ab_glyph`, `crossfont`) and is empty on systems without Wayland.
  CI checks this on a new winit program.

## 0.1.1

- The system font is read into memory (at most 64 MiB) instead of memory-mapped, so a
  font file replaced or truncated while a window is open can no longer crash the program.
  nexframe has no `unsafe` code now (`#![forbid(unsafe_code)]`), and memmap2 is gone.

## 0.1.0

First release, forked from sctk-adwaita 0.10.1.

- The title text is drawn with skrifa (the renderer of sctk-adwaita 0.12.0), so the
  unmaintained `ttf-parser` is no longer needed.
- The ab_glyph and crossfont renderers were removed; the feature is called `title`.
- The crate is empty on systems without Wayland.
