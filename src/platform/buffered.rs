use std::num::NonZeroU32;
use std::rc::Rc;

use desktop_cat::{assets::Frame, config::SPRITE_SIZE, render};
use softbuffer::{Context, Surface};
use winit::window::Window;

pub struct Presenter(Surface<Rc<Window>, Rc<Window>>);

impl Presenter {
    pub fn new(window: &Rc<Window>) -> Self {
        let context =
            Context::new(window.clone()).expect("failed to create the softbuffer context");
        let surface = Surface::new(&context, window.clone()).expect("failed to create the surface");
        Self(surface)
    }

    pub fn present(&mut self, frame: &Frame, flip: bool) {
        let side = NonZeroU32::new(SPRITE_SIZE).expect("SPRITE_SIZE must be non-zero");
        self.0
            .resize(side, side)
            .expect("failed to resize the surface");
        let mut buffer = self.0.buffer_mut().expect("failed to get the pixel buffer");
        render::draw_frame(&mut buffer, SPRITE_SIZE as usize, frame, flip);
        buffer.present().expect("failed to present the frame");
    }
}
