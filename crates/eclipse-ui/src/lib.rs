//! eclipse-ui: the Metro-style toolkit for Metallium-OS. Typography-led, flat colour, motion instead of chrome.
//!
//! Everything that is not drawing is plain integer logic (no floating point, no allocation, no clock of its own: time is passed in), so it is host-tested with
//! scripted traces. Drawing sits on `metallium-gfx`, pointer events and gestures on `metallium-input`.
#![no_std]
#![forbid(unsafe_code)]

pub mod anim;
pub mod fonts;
pub mod metrics;
pub mod scroll;
pub mod theme;
pub mod tile;
