# Contributing

Bug reports and pull requests are welcome. Please run `cargo test` and
`cargo clippy --all-targets -- -D warnings` on Linux before opening one.
`cargo test -- --include-ignored` also draws Thai text; it needs fontconfig and a Thai font
(`fonts-thai-tlwg` on Debian and Ubuntu). Fixes that
also apply to sctk-adwaita are worth sending upstream too.

## Releasing

1. Raise `version` in `Cargo.toml`, and update `CHANGELOG.md` and the tag in `README.md`.
2. Merge that to `main`.
3. Tag it with that version and push the tag: `git tag v0.1.4 && git push origin v0.1.4`.

The release workflow then runs CI and publishes to crates.io. It needs the repository secret
`CARGO_REGISTRY_TOKEN`. Started by hand, it does all of this except publishing.
