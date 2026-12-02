//! Integration tests: the cat and the walk animation running together
//! for a long time, using only the public API of the library.

use std::collections::HashSet;

use desktop_cat::assets;
use desktop_cat::config::{FLOOR_MARGIN, SPRITE_SIZE, TICK, WALK_FRAME, WALK_SPEED};
use desktop_cat::sim::{Animation, Cat, Rect};

const SCREEN: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 1366.0,
    height: 768.0,
};

fn ticks_in(seconds: u64) -> u64 {
    seconds * 1000 / TICK.as_millis() as u64
}

#[test]
fn cat_stays_on_the_floor_and_on_screen_for_ten_minutes() {
    let size = SPRITE_SIZE as f32;
    let mut cat = Cat::new(size, WALK_SPEED);

    for _ in 0..ticks_in(600) {
        cat.update(TICK.as_secs_f32(), SCREEN, FLOOR_MARGIN);

        assert!(cat.x >= SCREEN.x);
        assert!(cat.x + size <= SCREEN.right());
        assert_eq!(cat.y, SCREEN.bottom() - size - FLOOR_MARGIN);
    }
}

#[test]
fn cat_patrols_from_one_edge_to_the_other() {
    let size = SPRITE_SIZE as f32;
    let mut cat = Cat::new(size, WALK_SPEED);
    let mut turns = 0;
    let mut facing_right = cat.facing_right();

    for _ in 0..ticks_in(600) {
        cat.update(TICK.as_secs_f32(), SCREEN, FLOOR_MARGIN);
        if cat.facing_right() != facing_right {
            facing_right = cat.facing_right();
            turns += 1;
        }
    }

    // About 36000 px of walking over a ~1300 px track is roughly 27 crossings.
    assert!(turns >= 20, "expected many patrols, got {turns} turns");
}

#[test]
fn cat_respects_a_monitor_that_does_not_start_at_the_origin() {
    let size = SPRITE_SIZE as f32;
    let second_monitor = Rect::new(1366.0, 0.0, 1920.0, 1080.0);
    let mut cat = Cat::new(size, WALK_SPEED);

    for _ in 0..ticks_in(300) {
        cat.update(TICK.as_secs_f32(), second_monitor, FLOOR_MARGIN);
        assert!(cat.x >= second_monitor.x);
        assert!(cat.x + size <= second_monitor.right());
    }
}

#[test]
fn walk_animation_shows_every_frame_of_the_sprite_sheet() {
    let frames = assets::walk_frames();
    let mut animation = Animation::new(frames.len(), WALK_FRAME);
    let mut seen = HashSet::new();

    for _ in 0..ticks_in(10) {
        animation.advance(TICK);
        seen.insert(animation.current_frame());
    }

    assert_eq!(seen.len(), frames.len());
}
