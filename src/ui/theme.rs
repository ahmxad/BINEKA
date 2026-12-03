//! Colors and sizes of the selection window.
//!
//! Colors are opaque `0x00RRGGBB` values.

/// Window background.
pub const BACKGROUND: u32 = 0x00F6_F1E9;
/// Card background.
pub const CARD: u32 = 0x00FF_FFFF;
/// Card background while the mouse is over it.
pub const CARD_HOVER: u32 = 0x00FF_F8EE;
/// Card border.
pub const CARD_BORDER: u32 = 0x00DD_D5C8;
/// Accent color: the expanded card border and the primary button.
pub const ACCENT: u32 = 0x00F0_8A24;
/// Primary button while the mouse is over it.
pub const ACCENT_HOVER: u32 = 0x00D9_7414;
/// Text on top of the accent color.
pub const ACCENT_TEXT: u32 = 0x00FF_FFFF;
/// Main text color.
pub const TEXT: u32 = 0x0036_2F2A;
/// Secondary text color.
pub const TEXT_MUTED: u32 = 0x0089_8176;
/// Secondary button background.
pub const BUTTON: u32 = 0x00E9_E2D6;
/// Secondary button while the mouse is over it.
pub const BUTTON_HOVER: u32 = 0x00DD_D4C5;

/// Outer margin of the window content.
pub const MARGIN: f32 = 20.0;
/// Height of the title area.
pub const HEADER_HEIGHT: f32 = 92.0;
/// Height of a collapsed card.
pub const CARD_HEIGHT: f32 = 96.0;
/// Additional height of an expanded card.
pub const INFO_HEIGHT: f32 = 150.0;
/// Vertical gap between cards.
pub const CARD_GAP: f32 = 12.0;
/// Height of the footer with the Hide and Quit buttons.
pub const FOOTER_HEIGHT: f32 = 72.0;
/// Height of every button.
pub const BUTTON_HEIGHT: f32 = 40.0;
/// Width of the "Choose" button inside an expanded card.
pub const CHOOSE_WIDTH: f32 = 170.0;
/// Width of the footer buttons.
pub const FOOTER_BUTTON_WIDTH: f32 = 130.0;
/// Inner padding of a card.
pub const PADDING: f32 = 16.0;
/// Corner radius of cards and buttons.
pub const RADIUS: f32 = 12.0;
