//! The small transparent window in which the chosen cat walks around.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Duration;

use bineka::assets::{self, CatSprites};
use bineka::cats::CatProfile;
use bineka::config::{FLOOR_MARGIN, REACTION_FRAME, SPRITE_SIZE};
use bineka::render;
use bineka::sim::{Animation, Cat, Playback, Rect};
use softbuffer::{Context, Surface};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use crate::platform;

/// Something the application has to react to.
pub enum PetEvent {
    /// The user asked for the cat selection window (right click on the cat).
    OpenPicker,
}

/// A cat walking in its own window.
pub struct PetWindow {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    area: Rect,
    cat: Cat,
    walk: Animation,
    reaction: Option<Playback>,
    sprites: CatSprites,
}

impl PetWindow {
    /// Creates the window for the given cat.
    pub fn new(event_loop: &ActiveEventLoop, profile: &'static CatProfile) -> Self {
        let sprites = assets::load_sprites(profile.id).expect("every catalog cat has sprites");
        let window = Rc::new(platform::create_pet_window(event_loop));
        let context =
            Context::new(window.clone()).expect("failed to create the softbuffer context");
        let surface = Surface::new(&context, window.clone()).expect("failed to create the surface");
        let area = platform::screen_area(&window, event_loop);
        window.request_redraw();

        Self {
            window,
            surface,
            area,
            cat: Cat::new(SPRITE_SIZE as f32, profile.speed),
            walk: Animation::new(sprites.walk.len(), profile.walk_frame),
            reaction: None,
            sprites,
        }
    }

    /// The identifier of the underlying window.
    pub fn id(&self) -> WindowId {
        self.window.id()
    }

    /// Handles a window event. Returns something the application must react
    /// to, if anything.
    pub fn handle_event(&mut self, event: &WindowEvent) -> Option<PetEvent> {
        match event {
            WindowEvent::RedrawRequested => {
                self.redraw();
                None
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } => match button {
                MouseButton::Left => {
                    self.start_reaction();
                    None
                }
                MouseButton::Right => Some(PetEvent::OpenPicker),
                _ => None,
            },
            _ => None,
        }
    }

    /// Moves the simulation forward by `dt`.
    pub fn tick(&mut self, dt: Duration) {
        let mut changed = false;

        if let Some(reaction) = &mut self.reaction {
            // The cat stands still while it reacts.
            changed |= reaction.advance(dt);
            if reaction.is_finished() {
                self.reaction = None;
                changed = true;
            }
        } else {
            let was_facing_right = self.cat.facing_right();
            self.cat.update(dt.as_secs_f32(), self.area, FLOOR_MARGIN);
            self.window
                .set_outer_position(PhysicalPosition::new(self.cat.x as i32, self.cat.y as i32));
            changed |= self.walk.advance(dt);
            changed |= was_facing_right != self.cat.facing_right();
        }

        // Redraw only when something visible changed, so the process stays
        // idle most of the time.
        if changed {
            self.window.request_redraw();
        }
    }

    fn start_reaction(&mut self) {
        if self.reaction.is_none() {
            self.reaction = Some(Playback::new(self.sprites.react.len(), REACTION_FRAME));
            self.window.request_redraw();
        }
    }

    fn redraw(&mut self) {
        let frame = match &self.reaction {
            Some(reaction) => &self.sprites.react[reaction.current_frame()],
            None => &self.sprites.walk[self.walk.current_frame()],
        };
        let flip = !self.cat.facing_right();

        let side = NonZeroU32::new(SPRITE_SIZE).expect("SPRITE_SIZE must be non-zero");
        self.surface
            .resize(side, side)
            .expect("failed to resize the surface");
        let mut buffer = self
            .surface
            .buffer_mut()
            .expect("failed to get the pixel buffer");
        render::draw_frame(&mut buffer, SPRITE_SIZE as usize, frame, flip);
        buffer.present().expect("failed to present the frame");
    }
}
