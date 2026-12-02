//! Entry point of the desktop cat application.

#![forbid(unsafe_code)]

mod app;
mod platform;

fn main() {
    let event_loop = platform::create_event_loop();
    let mut app = app::App::new();
    event_loop
        .run_app(&mut app)
        .expect("the event loop terminated with an error");
}
