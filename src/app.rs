//! Application wiring: connects winit events to the simulation and renderer.
//!
//! This module contains no cat behaviour and no drawing code; it only
//! coordinates the other modules.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Instant;

use desktop_cat::assets::{self, Frame};
use desktop_cat::config::{FLOOR_MARGIN, SPRITE_SIZE, TICK, WALK_FRAME, WALK_SPEED};
use desktop_cat::render;
use desktop_cat::sim::{Animation, Cat, Rect};
use softbuffer::{Context, Surface};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalPosition;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, ControlFlow};
use winit::window::{Window, WindowId};

/// Resources that only exist once the window has been created.
struct Gui {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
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
        let Some(gui) = &self.gui else { return };

        let now = Instant::now();
        let elapsed = now.duration_since(self.last_tick);
        self.last_tick = now;

        let was_facing_right = self.cat.facing_right();
        self.cat
            .update(elapsed.as_secs_f32(), gui.area, FLOOR_MARGIN);
        gui.window
            .set_outer_position(PhysicalPosition::new(self.cat.x as i32, self.cat.y as i32));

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

        let side = NonZeroU32::new(SPRITE_SIZE).expect("SPRITE_SIZE must be non-zero");
        gui.surface
            .resize(side, side)
            .expect("failed to resize the surface");
        let mut buffer = gui
            .surface
            .buffer_mut()
            .expect("failed to get the pixel buffer");
        render::draw_frame(&mut buffer, SPRITE_SIZE as usize, frame, flip);
        buffer.present().expect("failed to present the frame");
    }
}

impl ApplicationHandler for App {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.gui.is_some() {
            return;
        }
        let window = Rc::new(crate::platform::create_window(event_loop));
        let context =
            Context::new(window.clone()).expect("failed to create the softbuffer context");
        let surface = Surface::new(&context, window.clone()).expect("failed to create the surface");
        let area = crate::platform::screen_area(&window, event_loop);

        self.gui = Some(Gui {
            window: window.clone(),
            surface,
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
