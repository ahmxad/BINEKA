//! Entry point of the bineka desktop cat application.

#![forbid(unsafe_code)]
// Without this, Windows opens a console window next to the cat.
#![windows_subsystem = "windows"]

mod app;
mod pet_window;
mod picker_window;
mod platform;

fn main() {
    let event_loop = platform::create_event_loop();
    let mut app = app::App::new();
    event_loop
        .run_app(&mut app)
        .expect("the event loop terminated with an error");
}
