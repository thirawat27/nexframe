# nexframe

An Adwaita-like window frame for Smithay's client toolkit: the title bar of a window
on Wayland desktops that draw none of their own.

nexframe is a fork of [sctk-adwaita](https://github.com/PolyMeilex/sctk-adwaita) 0.10.1
by Bartłomiej Maryńczak, maintained for QBNex. It is not affiliated with or endorsed by
the sctk-adwaita authors.

Changes from 0.10.1:

- The title is drawn by the skrifa renderer of sctk-adwaita 0.12.0. The ab_glyph and
  crossfont renderers are gone, and with ab_glyph the unmaintained `ttf-parser`.
- The feature that turns title text on is called `title`.
- No `unsafe` code: the system font is read into memory instead of memory-mapped, so a
  font package update while a window is open cannot crash the program.

## Licenses

MIT, see [LICENSE](LICENSE). The built-in fallback font `src/title/Cantarell-Regular.ttf`
is Cantarell, under the SIL Open Font License 1.1, see [src/title/OFL.txt](src/title/OFL.txt).

## Using it

winit asks for `sctk-adwaita` by name, so an application takes nexframe through a small
forwarding crate and `[patch.crates-io]`:

```toml
# compat/sctk-adwaita/Cargo.toml
[package]
name = "sctk-adwaita"
version = "0.10.1"
edition = "2021"
publish = false

[dependencies]
nexframe = { version = "0.1", default-features = false }

[features]
default = ["ab_glyph"]
ab_glyph = ["nexframe/title"]
```

```rust
// compat/sctk-adwaita/src/lib.rs
pub use nexframe::*;
```

```toml
# your workspace Cargo.toml
[patch.crates-io]
sctk-adwaita = { path = "compat/sctk-adwaita" }
```

nexframe builds on Linux and the BSDs; on Windows and macOS it is an empty crate.
