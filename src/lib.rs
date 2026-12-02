//! # desktop-cat
//!
//! The platform-independent engine of a tiny desktop pet cat.
//!
//! The crate is split into small modules with a single responsibility each:
//!
//! - [`sim`]: pure simulation (movement, animation timing). No OS dependencies.
//! - [`assets`]: decodes the embedded sprite sheets into pixel buffers.
//! - [`render`]: copies sprite frames into a pixel buffer.
//! - [`config`]: every tunable constant in one place.
//!
//! The windowing code (winit and softbuffer) lives in the `desktop-cat`
//! binary, so everything in this library can be tested without a display.

#![forbid(unsafe_code)]
#![warn(missing_docs)]

pub mod assets;
pub mod config;
pub mod render;
pub mod sim;
