//! The small transparent window in which the chosen cat lives.

use std::num::NonZeroU32;
use std::rc::Rc;
use std::time::Duration;

use bineka::assets::{self, CatSprites};
use bineka::cats::{CatProfile, Reaction};
use bineka::config::{FLOOR_MARGIN, REACTION_FRAME, SPRITE_SIZE, TICK, WALK_TICK};
use bineka::render;
use bineka::sim::{Activity, Animation, Carry, Interval, Pet, Playback, Rect, Rng};
use softbuffer::{Context, Surface};
use winit::dpi::PhysicalPosition;
use winit::event::{ElementState, MouseButton, WindowEvent};
use winit::event_loop::ActiveEventLoop;
use winit::window::{Window, WindowId};

use crate::platform;

/// How often the monitor area is read again, so that resolution changes and
/// monitor hot-plugging are noticed.
const AREA_REFRESH_INTERVAL: Duration = Duration::from_secs(2);

/// Something the application has to react to.
pub enum PetEvent {
    /// The user asked for the cat selection window (right click on the cat).
    OpenPicker,
}

/// A cat living in its own window.
pub struct PetWindow {
    window: Rc<Window>,
    surface: Surface<Rc<Window>, Rc<Window>>,
    area: Rect,
    area_refresh: Interval,
    profile: &'static CatProfile,
    pet: Pet,
    sprites: CatSprites,
    /// The activity `animation` belongs to.
    animated: Activity,
    animation: Animation,
    reaction: Option<Playback>,
    /// Set while the cat is carried and until it has landed.
    carry: Option<Carry>,
    /// Where in the window the user holds the cat.
    grip: Option<PhysicalPosition<f64>>,
    cursor: PhysicalPosition<f64>,
}

impl PetWindow {
    /// Creates the window for the given cat.
    pub fn new(event_loop: &ActiveEventLoop, profile: &'static CatProfile) -> Self {
        let sprites = assets::load_sprites(profile.id).expect("every catalog cat has sprites");
        let window = Rc::new(platform::create_pet_window(event_loop));
        let context =
            Context::new(window.clone()).expect("failed to create the softbuffer context");
        let surface = Surface::new(&context, window.clone()).expect("failed to create the surface");
        let area = platform::screen_area(&window);
        window.request_redraw();

        let pet = Pet::new(
            SPRITE_SIZE as f32,
            profile.speed,
            profile.personality,
            Rng::new(platform::random_seed()),
        );
        let animated = pet.activity();
        let animation = Self::animation_for(profile, &sprites, animated);

        Self {
            window,
            surface,
            area,
            area_refresh: Interval::new(AREA_REFRESH_INTERVAL),
            profile,
            pet,
            sprites,
            animated,
            animation,
            reaction: None,
            carry: None,
            grip: None,
            cursor: PhysicalPosition::default(),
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
            WindowEvent::CursorMoved { position, .. } => {
                self.cursor = *position;
                self.follow_cursor();
                None
            }
            WindowEvent::MouseInput {
                state: ElementState::Released,
                button: MouseButton::Left,
                ..
            } => {
                self.put_down();
                None
            }
            WindowEvent::MouseInput {
                state: ElementState::Pressed,
                button,
                ..
            } => match button {
                MouseButton::Left => {
                    if self.profile.reaction == Reaction::PickUp {
                        self.pick_up();
                    } else {
                        self.poke();
                    }
                    None
                }
                MouseButton::Right => Some(PetEvent::OpenPicker),
                _ => None,
            },
            _ => None,
        }
    }

    /// How long the application may wait before the next tick: short while
    /// the cat walks, reacts or is carried, longer otherwise.
    pub fn tick_interval(&self) -> Duration {
        if self.reaction.is_some() || self.carry.is_some() || self.pet.activity() == Activity::Walk
        {
            WALK_TICK
        } else {
            TICK
        }
    }

    /// Moves the simulation forward by `dt`.
    pub fn tick(&mut self, dt: Duration) {
        self.refresh_area(dt);
        let mut redraw = false;

        if let Some(carry) = &mut self.carry {
            redraw |= carry.advance(dt);
            if carry.is_finished() {
                self.carry = None;
                redraw = true;
            }
        } else if let Some(reaction) = &mut self.reaction {
            // The cat stands still while it reacts.
            redraw |= reaction.advance(dt);
            if reaction.is_finished() {
                self.reaction = None;
                redraw = true;
            }
        } else {
            let update = self.pet.tick(dt, self.area, FLOOR_MARGIN);
            if update.moved {
                self.move_window();
            }
            self.sync_animation();
            redraw |= update.redraw | self.animation.advance(dt);
        }

        // Redraw only when something visible changed, so the process stays
        // idle most of the time.
        if redraw {
            self.window.request_redraw();
        }
    }

    /// Reads the monitor area again every `AREA_REFRESH_INTERVAL`.
    fn refresh_area(&mut self, dt: Duration) {
        if self.area_refresh.advance(dt) {
            self.area = platform::screen_area(&self.window);
        }
    }

    fn move_window(&self) {
        self.window.set_outer_position(PhysicalPosition::new(
            self.pet.x() as i32,
            self.pet.y() as i32,
        ));
    }

    /// The user pressed the mouse button on a cat that can be carried.
    fn pick_up(&mut self) {
        self.pet.pick_up();
        self.sync_animation();
        self.grip = Some(self.cursor);
        self.carry = Some(Carry::new());
        self.window.request_redraw();
    }

    /// Keeps the gripped spot of the cat under the cursor.
    fn follow_cursor(&mut self) {
        // Ask for the position: `Moved` events arrive after the cursor events
        // that already count from the new position.
        if let (Some(grip), Ok(origin)) = (self.grip, self.window.outer_position()) {
            self.pet.place(
                (f64::from(origin.x) + self.cursor.x - grip.x) as f32,
                (f64::from(origin.y) + self.cursor.y - grip.y) as f32,
            );
            self.move_window();
        }
    }

    /// The user let go: the cat stays where it is, but never off screen.
    fn put_down(&mut self) {
        if self.grip.take().is_none() {
            return;
        }
        if let Some(carry) = &mut self.carry {
            carry.put_down();
        }
        self.area = platform::screen_area(&self.window);
        if self.pet.tick(Duration::ZERO, self.area, FLOOR_MARGIN).moved {
            self.move_window();
        }
        self.window.request_redraw();
    }

    /// The user clicked the cat: it wakes up if it was asleep, and reacts.
    fn poke(&mut self) {
        if self.reaction.is_some() {
            return;
        }
        self.pet.wake_up();
        self.sync_animation();
        self.reaction = Some(Playback::new(self.sprites.react.len(), REACTION_FRAME));
        self.window.request_redraw();
    }

    /// Restarts the animation when the pet switched to another activity.
    fn sync_animation(&mut self) {
        let activity = self.pet.activity();
        if activity != self.animated {
            self.animated = activity;
            self.animation = Self::animation_for(self.profile, &self.sprites, activity);
        }
    }

    fn animation_for(profile: &CatProfile, sprites: &CatSprites, activity: Activity) -> Animation {
        Animation::new(
            sprites.frames(activity).len(),
            profile.frame_duration(activity),
        )
    }

    fn redraw(&mut self) {
        let frame = match (&self.carry, &self.reaction) {
            (Some(carry), _) => &self.sprites.react[carry.current_frame()],
            (None, Some(reaction)) => &self.sprites.react[reaction.current_frame()],
            (None, None) => &self.sprites.frames(self.animated)[self.animation.current_frame()],
        };
        let flip = !self.pet.facing_right();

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
