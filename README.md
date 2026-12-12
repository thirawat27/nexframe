# nexframe

An Adwaita-like window frame for Smithay's client toolkit: the title bar of a window
on Wayland desktops that draw none of their own.

nexframe is a fork of [sctk-adwaita](https://github.com/PolyMeilex/sctk-adwaita) 0.10.1
by Bartłomiej Maryńczak, maintained for QBNex. It is not affiliated with or endorsed by
the sctk-adwaita authors.

Changes from 0.10.1:

- The title is drawn by the skrifa renderer of sctk-adwaita 0.12.0. The ab_glyph and
  crossfont renderers are gone, and with ab_glyph the unmaintained `ttf-parser`.
- Characters the title font does not have are drawn with another installed font (found with
  `fc-match`), and the text is shaped with harfrust, so titles in Thai, Arabic, Chinese and so
  on are readable. sctk-adwaita 0.12 can do this with cosmic-text, which needs `ttf-parser`.
- The feature that turns title text on is called `title`.
- No `unsafe` code: the system font is read into memory instead of memory-mapped, so a
  font package update while a window is open cannot crash the program.

## Licenses

MIT, see [LICENSE](LICENSE). The built-in fallback font `src/title/Cantarell-Regular.ttf`
is Cantarell, under the SIL Open Font License 1.1, see [src/title/OFL.txt](src/title/OFL.txt).

## Using it

### Under winit 0.30 (and `egui`/`eframe`, `bevy`, anything built on it)

You don't change your code. Add these lines to the `Cargo.toml` of your workspace root:

```toml
[patch.crates-io]
sctk-adwaita = { git = "https://github.com/thirawat27/nexframe", tag = "v0.1.4" }
```

Cargo then builds a forwarding shim, [`shim/sctk-adwaita`](shim/sctk-adwaita), wherever winit
asks for `sctk-adwaita` 0.10. The shim is called `sctk-adwaita`, has version 0.10.1 and winit's
feature names (`ab_glyph`, `crossfont`; both draw the title with nexframe), and re-exports
nexframe. It is empty on Windows, macOS and Android, so the same patch is safe in a
cross-platform program. It is not published to crates.io, because the name belongs to
sctk-adwaita.

Check that `ttf-parser` is gone:

```sh
cargo tree -i ttf-parser    # error: package ID specification `ttf-parser` did not match any packages
```

If you can't fetch from git when you build (vendored or offline builds), copy
`shim/sctk-adwaita` into your repository, change its `nexframe` dependency from `path` to
`"0.1"`, and patch with `{ path = "third_party/sctk-adwaita" }` instead.

CI runs these steps on a fresh program that uses winit, on every change.

### Directly

```toml
[target.'cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))'.dependencies]
nexframe = "0.1"
```

and use `nexframe::AdwaitaFrame` where you would use `sctk_adwaita::AdwaitaFrame`.

nexframe builds on Linux and the BSDs; on Windows and macOS it is an empty crate.
winit 0.31 uses sctk-adwaita 0.12, which no longer needs `ttf-parser`; there you don't need
nexframe.
