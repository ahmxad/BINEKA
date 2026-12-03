//! # bineka
//!
//! The platform-independent engine of a tiny desktop pet cat.
//!
//! The crate is split into small modules with a single responsibility each:
//!
//! - [`sim`]: pure simulation (movement, animation timing). No OS dependencies.
//! - [`cats`]: the built-in cats and their personalities, as plain data.
//! - [`assets`]: decodes the embedded sprite sheets into pixel buffers.
//! - [`render`]: copies sprite frames into a pixel buffer.
//! - [`ui`]: the cat selection window, drawn on the CPU without a GUI toolkit.
//! - [`config`]: every tunable constant in one place.
//!
//! The windowing code (winit and softbuffer) lives in the `bineka` binary, so
//! everything in this library can be tested without a display.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod assets;
pub mod cats;
pub mod config;
pub mod render;
pub mod sim;
pub mod ui;
