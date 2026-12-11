//! The window in which the user selects a cat.
//!
//! The window itself is created once. Its contents (sprites, fonts, state)
//! only exist while it is visible, so hiding it gives the memory back.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Duration;

use bineka::config::PICKER_SIZE;
use bineka::ui::{Action, Picker};
use softbuffer::{Context, Surface};
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::{CursorIcon, Window, WindowId};

use crate::platform;

/// The cat selection window.
pub struct PickerWindow {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    ui: Option<Picker>,
    cursor: (f32, f32),
}

impl PickerWindow {
    /// Creates the window and shows it.
    pub fn new(event_loop: &ActiveEventLoop) -> Self {
        let window = Rc::new(platform::create_picker_window(event_loop));
        let context =
            Context::new(window.clone()).expect("failed to create the softbuffer context");
        let surface = Surface::new(&context, window.clone()).expect("failed to create the surface");
        window.request_redraw();

        Self {
            window,
            surface,
            ui: Some(Picker::new(PICKER_SIZE.0, PICKER_SIZE.1)),
            cursor: (-1.0, -1.0),
        }
    }

    /// The identifier of the underlying window.
    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    /// Whether the window is currently shown.
    pub fn is_visible(&self) -> bool {
        self.ui.is_some()
    }

    /// Shows the window again after it was hidden.
    pub fn show(&mut self) {
        if self.ui.is_none() {
            self.ui = Some(Picker::new(PICKER_SIZE.0, PICKER_SIZE.1));
        }
        self.window.set_visible(true);
        self.window.focus_window();
        self.window.request_redraw();
    }

    /// Hides the window and frees everything it was holding.
    pub fn hide(&mut self) {
        self.ui = None;
        self.window.set_visible(false);
    }

    /// Handles a window event. Returns what the application should do next.
    pub fn handle_event(&mut self, event: &WindowEvent) -> Action {
        let Some(ui) = &mut self.ui else {
            return Action::None;
        };

        match event {
            WindowEvent::RedrawRequested => {
                Self::redraw(&mut self.surface, ui);
                Action::None
            }
            WindowEvent::CursorMoved { position, .. } => {
                let (x, y) = (position.x as f32, position.y as f32);
                self.cursor = (x, y);
                if ui.on_cursor_moved(x, y) {
                    self.window.request_redraw();
                }
                self.window.set_cursor(if ui.is_clickable_at(x, y) {
                    CursorIcon::Pointer
                } else {
                    CursorIcon::Default
                });
                Action::None
            }
            WindowEvent::CursorLeft { .. } => {
                if ui.on_cursor_moved(-1.0, -1.0) {
                    self.window.request_redraw();
                }
                Action::None
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button: MouseButton::Left,
                ..
            } => {
                let action = ui.on_click(self.cursor.0, self.cursor.1);
                self.window.request_redraw();
                action
            }
            _ => Action::None,
        }
    }

    /// Moves the animations forward by `dt`. Does nothing while hidden.
    pub fn tick(&mut self, dt: Duration) {
        if let Some(ui) = &mut self.ui {
            if ui.tick(dt) {
                self.window.request_redraw();
            }
        }
    }

    fn redraw(surface: &mut Surface<Rc<Window>, Rc<Window>>, ui: &mut Picker) {
        let width = NonZeroU32::new(PICKER_SIZE.0).expect("picker width must be non-zero");
        let height = NonZeroU32::new(PICKER_SIZE.1).expect("picker height must be non-zero");
        surface
            .resize(width, height)
            .expect("failed to resize the surface");
        let mut buffer = surface
            .buffer_mut()
            .expect("failed to get the pixel buffer");
        ui.paint(&mut buffer);
        buffer.present().expect("failed to present the frame");
    }
}
