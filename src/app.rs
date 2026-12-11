//! Application wiring: routes winit events to the two windows.
//!
//! This module contains no cat behaviour and no drawing code; it only decides
//! which window handles which event and what happens after a user action.

use bineka::config::{TICK, WALK_TICK};
use bineka::ui::Action;
use std::time::{Duration, Instant};
use winit::application::ApplicationHandler;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::WindowId;

use crate::pet_window::{PetEvent, PetWindow};
use crate::picker_window::PickerWindow;

/// The application state driven by the winit event loop.
pub struct App {
    picker: Option<PickerWindow>,
    pet: Option<PetWindow>,
    last_tick: Instant,
}

impl App {
    /// Creates the application. Windows are created later, in `resumed`.
    pub fn new() -> Self {
        Self {
            picker: None,
            pet: None,
            last_tick: Instant::now(),
        }
    }

    /// The time until the next tick: short while the cat walks or the picker
    /// shows its walking cats.
    fn tick_interval(&self) -> Duration {
        if self.picker.as_ref().is_some_and(PickerWindow::is_visible) {
            return WALK_TICK;
        }
        match &self.pet {
            Some(pet) => pet.tick_interval(),
            None => TICK,
        }
    }

    fn handle_picker_event(&mut self, event_loop: &ActiveEventLoop, event: WindowEvent) {
        let Some(picker) = &mut self.picker else {
            return;
        };

        let action = if matches!(event, WindowEvent::CloseRequested) {
            Action::Hide
        } else {
            picker.handle_event(&event)
        };

        match action {
            Action::None => {}
            Action::Choose(profile) => {
                self.pet = Some(PetWindow::new(event_loop, profile));
                picker.hide();
            }
            // Without a cat, hiding would leave nothing to bring the program back.
            Action::Hide if self.pet.is_some() => picker.hide(),
            Action::Hide | Action::Quit => event_loop.exit(),
        }
    }

    fn handle_pet_event(&mut self, event: &WindowEvent) {
        let Some(pet) = &mut self.pet else { return };

        if let Some(PetEvent::OpenPicker) = pet.handle_event(event) {
            if let Some(picker) = &mut self.picker {
                picker.show();
            }
        }
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.picker.is_none() {
            self.picker = Some(PickerWindow::new(event_loop));
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: WindowId, event: WindowEvent) {
        if self.picker.as_ref().is_some_and(|picker| picker.id() == id) {
            self.handle_picker_event(event_loop, event);
        } else if self.pet.as_ref().is_some_and(|pet| pet.id() == id) {
            if matches!(event, WindowEvent::CloseRequested) {
                event_loop.exit();
            } else {
                self.handle_pet_event(&event);
            }
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        let elapsed = self.last_tick.elapsed();
        if elapsed >= self.tick_interval() {
            self.last_tick = Instant::now();
            if let Some(pet) = &mut self.pet {
                pet.tick(elapsed);
            }
            if let Some(picker) = &mut self.picker {
                picker.tick(elapsed);
            }
        }
        // Sleep until the next tick. The interval is read after ticking,
        // because the cat may have started or stopped walking.
        event_loop.set_control_flow(ControlFlow::WaitUntil(
            self.last_tick + self.tick_interval(),
        ));
    }
}
