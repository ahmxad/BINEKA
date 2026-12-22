//! Integration tests: every cat living on a screen for a long time, using
//! only the public API of the library.

use std::collections::HashSet;
use std::time::Duration;

use bineka::assets;
use bineka::cats::{catalog, CatProfile};
use bineka::config::{FLOOR_MARGIN, SPRITE_SIZE, TICK, WALK_TICK};
use bineka::sim::{Activity, Animation, Pet, Rect, Rng};

const SCREEN: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 1366.0,
    height: 768.0,
};

fn ticks_in(seconds: u64) -> u64 {
    seconds * 1000 / TICK.as_millis() as u64
}

fn pet_for(profile: &CatProfile, seed: u64) -> Pet {
    Pet::new(
        SPRITE_SIZE as f32,
        profile.speed,
        profile.personality,
        Rng::new(seed),
    )
}

#[test]
fn every_cat_stays_on_the_floor_and_on_screen_for_an_hour() {
    let size = SPRITE_SIZE as f32;

    for profile in catalog() {
        let mut pet = pet_for(profile, 1);
        for _ in 0..ticks_in(3600) {
            pet.tick(TICK, SCREEN, FLOOR_MARGIN);

            assert!(pet.x() >= SCREEN.x, "{}", profile.name);
            assert!(pet.x() + size <= SCREEN.right(), "{}", profile.name);
            assert_eq!(pet.y(), SCREEN.bottom() - size - FLOOR_MARGIN);
        }
    }
}

#[test]
fn pets_respect_a_monitor_that_does_not_start_at_the_origin() {
    let size = SPRITE_SIZE as f32;
    let second_monitor = Rect::new(1366.0, 0.0, 1920.0, 1080.0);

    for profile in catalog() {
        let mut pet = pet_for(profile, 2);
        for _ in 0..ticks_in(600) {
            pet.tick(TICK, second_monitor, FLOOR_MARGIN);
            assert!(pet.x() >= second_monitor.x, "{}", profile.name);
            assert!(pet.x() + size <= second_monitor.right(), "{}", profile.name);
        }
    }
}

#[test]
fn a_pet_survives_the_screen_getting_smaller() {
    let size = SPRITE_SIZE as f32;
    let mut pet = pet_for(&catalog()[0], 3);
    for _ in 0..ticks_in(120) {
        pet.tick(TICK, SCREEN, FLOOR_MARGIN);
    }

    let small = Rect::new(0.0, 0.0, 800.0, 600.0);
    pet.tick(TICK, small, FLOOR_MARGIN);
    assert!(pet.x() + size <= small.right());
    assert_eq!(pet.y(), small.bottom() - size - FLOOR_MARGIN);
}

#[test]
fn a_long_pause_does_not_break_anything() {
    // For example the computer was asleep for eight hours.
    let mut pet = pet_for(&catalog()[1], 4);
    pet.tick(Duration::from_secs(8 * 3600), SCREEN, FLOOR_MARGIN);
    assert!(Activity::ALL.contains(&pet.activity()));
    assert!(pet.x() >= SCREEN.x && pet.x() <= SCREEN.right());
}

#[test]
fn every_animation_of_every_cat_shows_all_of_its_frames() {
    for profile in catalog() {
        let sprites = assets::load_sprites(profile.id).unwrap();

        for activity in Activity::ALL {
            if profile.personality.weight(activity) == 0 {
                continue;
            }
            let frames = sprites.frames(activity).len();
            let mut animation = Animation::new(frames, profile.frame_duration(activity));
            let mut seen = HashSet::new();

            // The same tick the application uses for this activity.
            let tick = if activity == Activity::Walk {
                WALK_TICK
            } else {
                TICK
            };
            for _ in 0..ticks_in(60) {
                animation.advance(tick);
                seen.insert(animation.current_frame());
            }
            assert_eq!(seen.len(), frames, "{} {activity:?}", profile.name);
        }
    }
}
