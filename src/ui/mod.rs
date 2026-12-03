//! The cat selection window.
//!
//! Everything here is drawn on the CPU into a plain pixel buffer, without a
//! GUI toolkit, because a toolkit would cost far more memory than the whole
//! rest of the program. The module is split by responsibility:
//!
//! - [`theme`]: colors and sizes.
//! - [`canvas`]: drawing primitives (rectangles, sprites).
//! - [`text`]: text rendering.
//! - [`layout`]: where every element is, and what a click hits.
//! - [`state`]: what the user has done so far (pure logic, no drawing).
//! - [`paint`]: draws a state into a canvas.
//! - [`picker`]: ties the above together behind one small API.
//!
//! None of it needs a window, so all of it can be tested headlessly.

pub mod canvas;
pub mod layout;
pub mod paint;
pub mod picker;
pub mod state;
pub mod text;
pub mod theme;

pub use picker::Picker;
pub use state::Action;
