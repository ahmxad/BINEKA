//! Colors and sizes of the selection window.
//!
//! Colors are opaque `0x00RRGGBB` values.

/// Window background below the room.
pub const BACKGROUND: u32 = 0x00FA_FBFA;
/// Wall of the room. Mid-tone, so that light and dark cats both stand out.
pub const WALL: u32 = 0x00BF_D5CD;
/// Floor of the room.
pub const FLOOR: u32 = 0x00E6_D3B8;
/// Trim of the room: the skirting board and the window frame.
pub const TRIM: u32 = 0x00F7_FAF8;
/// Sky behind the window of the room.
pub const SKY: u32 = 0x00DC_EEF4;
/// Rug of a cat.
pub const RUG: u32 = 0x00F3_E8D8;
/// The same while the mouse is over it.
pub const RUG_HOVER: u32 = 0x00FF_FAF1;
/// Rug of the selected cat.
pub const RUG_SELECTED: u32 = 0x008A_B6AB;
/// Accent color: the outline of the selected cat's rug and the primary button.
pub const ACCENT: u32 = 0x0024_6B5E;
/// Primary button while the mouse is over it.
pub const ACCENT_HOVER: u32 = 0x001B_5449;
/// Text on top of the accent color.
pub const ACCENT_TEXT: u32 = 0x00FF_FFFF;
/// Main text color.
pub const TEXT: u32 = 0x001F_2E2A;
/// Secondary text color.
pub const TEXT_MUTED: u32 = 0x0058_6B65;
/// Secondary button background.
pub const BUTTON: u32 = 0x00E9_EFEC;
/// Secondary button while the mouse is over it.
pub const BUTTON_HOVER: u32 = 0x00D9_E3DF;

/// Outer margin of the window content.
pub const MARGIN: f32 = 24.0;
/// Height of the room.
pub const ROOM_HEIGHT: f32 = 254.0;
/// Height of the floor inside the room.
pub const FLOOR_HEIGHT: f32 = 92.0;
/// Height of the skirting board.
pub const SKIRTING_HEIGHT: f32 = 6.0;
/// Size `(width, height)` of the window in the room, frame included.
pub const ROOM_WINDOW: (f32, f32) = (104.0, 84.0);
/// Thickness of the window frame and its bars.
pub const ROOM_WINDOW_FRAME: f32 = 6.0;
/// Size `(width, height)` of the place of one cat: the cat, its rug and its
/// name.
pub const SPOT_SIZE: (f32, f32) = (150.0, 112.0);
/// Distance between the places of the cats and the bottom of the room.
pub const SPOT_BOTTOM: f32 = 10.0;
/// Size `(width, height)` of a rug.
pub const RUG_SIZE: (f32, f32) = (132.0, 30.0);
/// How far a rug reaches below the bottom of its cat.
pub const RUG_BELOW_CAT: f32 = 12.0;
/// Width of the outline of the selected cat's rug.
pub const OUTLINE: f32 = 2.0;
/// Width of the column with the buttons.
pub const BUTTONS_WIDTH: f32 = 220.0;
/// Gap between neighbouring elements.
pub const GAP: f32 = 12.0;
/// Height of every button.
pub const BUTTON_HEIGHT: f32 = 48.0;
/// Corner radius of buttons.
pub const RADIUS: f32 = 14.0;
