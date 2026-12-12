//! eclipse-ui: the Metro-style toolkit for Metallium-OS. Typography-led, flat colour, motion instead of chrome.
//!
//! Everything that is not drawing is plain integer logic (no floating point, no clock of its own: time is passed in; only text fields allocate, for their string), so it is host-tested with
//! scripted traces. Drawing sits on `metallium-gfx`, pointer events and gestures on `metallium-input`.
#![no_std]
#![forbid(unsafe_code)]
extern crate alloc;
#[cfg(test)]
extern crate std;

/// The command-list types the toolkit records into, for programs that only need to run one.
pub use metallium_draw;

pub mod anim;
pub mod fonts;
pub mod form;
pub mod metrics;
pub mod metro;
pub mod osk;
pub mod scroll;
pub mod theme;
pub mod tile;
pub mod time;
pub mod widgets;
