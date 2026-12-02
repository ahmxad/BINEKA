//! Application wiring: connects winit events to the simulation and renderer.
//!
//! This module contains no cat behaviour and no drawing code; it only
//! coordinates the other modules.

use std::rc::Rc;
use std::time::Instant;

use desktop_cat::assets::{self, Frame};
use desktop_cat::config::{FLOOR_MARGIN, SPRITE_SIZE, TICK, WALK_FRAME, WALK_SPEED};
use desktop_cat::sim::{Animation, Cat, Rect};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalPosition;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};

use crate::platform::{self, Monitor, Presenter};

/// Resources that only exist once the window has been created.
struct Gui {
    window: Rc<Window>,
    presenter: Presenter,
    monitor: Monitor,
    area: Rect,
}

/// The application state driven by the winit event loop.
pub struct App {
    cat: Cat,
    walk: Animation,
    walk_frames: Vec<Frame>,
    gui: Option<Gui>,
    last_tick: Instant,
}

impl App {
    /// Creates the application. The window is created later, in `resumed`.
    pub fn new() -> Self {
        let walk_frames = assets::walk_frames();
        Self {
            cat: Cat::new(SPRITE_SIZE as f32, WALK_SPEED),
            walk: Animation::new(walk_frames.len(), WALK_FRAME),
            walk_frames,
            gui: None,
            last_tick: Instant::now(),
        }
    }

    /// Advances the simulation and moves the window.
    fn tick(&mut self) {
        let Some(gui) = &mut self.gui else { return };

        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick);
        self.last_tick = now;

        let was_facing_right = self.cat.facing_right();
        let position = walk_position(
            &mut self.cat,
            elapsed.as_secs_f32(),
            &mut gui.area,
            gui.monitor.area(&gui.window),
        );
        gui.window.set_outer_position(position);

        // Redraw only when something visible changed (frame or direction),
        // so the process stays idle most of the time.
        let frame_changed = self.walk.advance(elapsed);
        let turned = was_facing_right != self.cat.facing_right();
        if frame_changed || turned {
            gui.window.request_redraw();
        }
    }

    /// Draws the current animation frame into the window.
    fn redraw(&mut self) {
        let Some(gui) = &mut self.gui else { return };
        let frame = &self.walk_frames[self.walk.current_frame()];
        let flip = !self.cat.facing_right();

        gui.presenter.present(frame, flip);
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gui.is_some() {
            return;
        }
        let window = Rc::new(platform::create_window(event_loop));
        let presenter = Presenter::new(&window);
        let monitor = Monitor::new(&window);
        let area = monitor
            .area(&window)
            .unwrap_or_else(platform::fallback_area);

        self.gui = Some(Gui {
            window: window.clone(),
            presenter,
            monitor,
            area,
        });
        window.request_redraw();
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _id: WindowId, event: WindowEvent) {
        match event {
            WindowEvent::CloseRequested => event_loop.exit(),
            WindowEvent::RedrawRequested => self.redraw(),
            _ => {}
        }
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        if self.last_tick.elapsed() >= TICK {
            self.tick();
        }
        // Sleep until the next tick: CPU usage stays near zero.
        event_loop.set_control_flow(ControlFlow::WaitUntil(self.last_tick + TICK));
    }
}

/// Refreshes the walk area before computing the window's next position.
fn walk_position(
    cat: &mut Cat,
    dt: f32,
    area: &mut Rect,
    observed: Option<Rect>,
) -> PhysicalPosition<i32> {
    if let Some(new_area) = observed.filter(|new_area| new_area != area) {
        *area = new_area;
    }
    cat.update(dt, *area, FLOOR_MARGIN);
    // Keep the sprite on screen if the display is too short for the floor margin.
    cat.y = cat.y.max(area.y);
    PhysicalPosition::new(cat.x as i32, cat.y as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clamps_the_next_position_to_changed_bounds_and_retains_them() {
        let mut cat = Cat::new(SPRITE_SIZE as f32, WALK_SPEED);
        let mut area = Rect::new(0.0, 0.0, 1920.0, 1080.0);
        cat.x = 1800.0;
        // An offset display that is tall enough for the cat but not its margin.
        let changed = Rect::new(-400.0, 100.0, 400.0, 80.0);

        let position = walk_position(&mut cat, 0.08, &mut area, Some(changed));
        assert_eq!(area, changed);
        assert_eq!(position, PhysicalPosition::new(-(SPRITE_SIZE as i32), 100));

        let position = walk_position(&mut cat, 0.0, &mut area, None);
        assert_eq!(area, changed);
        assert_eq!(position, PhysicalPosition::new(-(SPRITE_SIZE as i32), 100));
    }
}
