//! Integration tests: the embedded sprites of every cat.

use bineka::assets::{self, CatSprites};
use bineka::cats::catalog;

fn all_animations() -> Vec<(String, Vec<Vec<u32>>)> {
    catalog()
        .iter()
        .flat_map(|profile| {
            let CatSprites {
                idle,
                sit,
                sleep,
                carry,
                play,
                stretch,
            } = assets::load_sprites(profile.id).unwrap();
            [
                (format!("{} idle", profile.name), idle),
                (format!("{} sit", profile.name), sit),
                (format!("{} sleep", profile.name), sleep),
                (format!("{} carry", profile.name), carry),
                (format!("{} play", profile.name), play),
                (format!("{} stretch", profile.name), stretch),
            ]
        })
        .collect()
}

#[test]
fn every_frame_of_every_animation_is_visible() {
    for (name, frames) in all_animations() {
        for (index, frame) in frames.iter().enumerate() {
            assert!(
                frame.iter().any(|pixel| pixel >> 24 == 0xFF),
                "{name} frame {index} has no opaque pixel"
            );
        }
    }
}

#[test]
fn all_sprite_sheets_are_premultiplied() {
    for (name, frames) in all_animations() {
        for frame in frames {
            for pixel in frame {
                let alpha = pixel >> 24;
                let (r, g, b) = ((pixel >> 16) & 0xFF, (pixel >> 8) & 0xFF, pixel & 0xFF);
                assert!(r <= alpha && g <= alpha && b <= alpha, "{name}");
            }
        }
    }
}

#[test]
fn the_cats_look_different_from_each_other() {
    let frames: Vec<Vec<u32>> = catalog()
        .iter()
        .map(|profile| assets::load_sprites(profile.id).unwrap().idle.remove(0))
        .collect();
    assert_ne!(frames[0], frames[1]);
    assert_ne!(frames[1], frames[2]);
    assert_ne!(frames[0], frames[2]);
}

#[test]
fn the_animations_of_one_cat_look_different_from_each_other() {
    for profile in catalog() {
        let sprites = assets::load_sprites(profile.id).unwrap();
        let animations = [&sprites.idle, &sprites.sit, &sprites.sleep, &sprites.carry];
        for (i, a) in animations.iter().enumerate() {
            for b in &animations[i + 1..] {
                assert_ne!(a, b, "{}", profile.name);
            }
        }
    }
}

#[test]
fn every_activity_a_cat_does_has_sprites() {
    use bineka::sim::Activity;

    for profile in catalog() {
        let sprites = assets::load_sprites(profile.id).unwrap();
        for activity in Activity::ALL {
            assert_eq!(
                sprites.frames(activity).is_empty(),
                profile.personality.weight(activity) == 0,
                "{} {activity:?}",
                profile.name
            );
        }
    }
}
