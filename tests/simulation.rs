//! Integration tests: every cat and its walk animation running for a long
//! time, using only the public API of the library.

use std::collections::HashSet;

use bineka::assets;
use bineka::cats::catalog;
use bineka::config::{FLOOR_MARGIN, SPRITE_SIZE, TICK};
use bineka::sim::{Animation, Cat, Rect};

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
fn every_cat_stays_on_the_floor_and_on_screen_for_ten_minutes() {
    let size = SPRITE_SIZE as f32;

    for profile in catalog() {
        let mut cat = Cat::new(size, profile.speed);
        for _ in 0..ticks_in(600) {
            cat.update(TICK.as_secs_f32(), SCREEN, FLOOR_MARGIN);

            assert!(cat.x >= SCREEN.x, "{}", profile.name);
            assert!(cat.x + size <= SCREEN.right(), "{}", profile.name);
            assert_eq!(cat.y, SCREEN.bottom() - size - FLOOR_MARGIN);
        }
    }
}

#[test]
fn faster_cats_patrol_more_often_than_slower_ones() {
    let size = SPRITE_SIZE as f32;
    let turns: Vec<u32> = catalog()
        .iter()
        .map(|profile| {
            let mut cat = Cat::new(size, profile.speed);
            let mut facing_right = cat.facing_right();
            let mut turns = 0;
            for _ in 0..ticks_in(600) {
                cat.update(TICK.as_secs_f32(), SCREEN, FLOOR_MARGIN);
                if cat.facing_right() != facing_right {
                    facing_right = cat.facing_right();
                    turns += 1;
                }
            }
            turns
        })
        .collect();

    // Catalog order: Mango (fast), Shadow (slow), Snow (medium).
    assert!(
        turns[0] > turns[2] && turns[2] > turns[1],
        "turns: {turns:?}"
    );
    assert!(
        turns[1] >= 1,
        "even the slowest cat reaches an edge in ten minutes"
    );
}

#[test]
fn cat_respects_a_monitor_that_does_not_start_at_the_origin() {
    let size = SPRITE_SIZE as f32;
    let second_monitor = Rect::new(1366.0, 0.0, 1920.0, 1080.0);
    let mut cat = Cat::new(size, catalog()[0].speed);

    for _ in 0..ticks_in(300) {
        cat.update(TICK.as_secs_f32(), second_monitor, FLOOR_MARGIN);
        assert!(cat.x >= second_monitor.x);
        assert!(cat.x + size <= second_monitor.right());
    }
}

#[test]
fn every_walk_animation_shows_every_frame_of_its_sprite_sheet() {
    for profile in catalog() {
        let sprites = assets::load_sprites(profile.id).unwrap();
        let mut animation = Animation::new(sprites.walk.len(), profile.walk_frame);
        let mut seen = HashSet::new();

        for _ in 0..ticks_in(10) {
            animation.advance(TICK);
            seen.insert(animation.current_frame());
        }

        assert_eq!(seen.len(), sprites.walk.len(), "{}", profile.name);
    }
}
