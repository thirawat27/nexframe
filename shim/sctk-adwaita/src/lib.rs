// Forwarding shim for nexframe. The public API of sctk-adwaita 0.10.1 is kept by nexframe.

#![cfg(all(unix, not(any(target_vendor = "apple", target_os = "android"))))]
#![doc = "Re-exports [`nexframe`] under the `sctk-adwaita` name."]

pub use nexframe::*;