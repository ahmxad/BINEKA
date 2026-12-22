//! Integration tests: embedded assets flowing through the renderer.

use bineka::assets::{self, CatSprites};
use bineka::cats::catalog;
use bineka::config::SPRITE_SIZE;
use bineka::render::draw_frame;

const SIDE: usize = SPRITE_SIZE as usize;

fn all_animations() -> Vec<(String, Vec<Vec<u32>>)> {
    catalog()
        .iter()
        .flat_map(|profile| {
            let CatSprites {
                walk,
                idle,
                sit,
                sleep,
                react,
                play,
                stretch,
            } = assets::load_sprites(profile.id).unwrap();
            [
                (format!("{} walk", profile.name), walk),
                (format!("{} idle", profile.name), idle),
                (format!("{} sit", profile.name), sit),
                (format!("{} sleep", profile.name), sleep),
                (format!("{} react", profile.name), react),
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
        let animations = [
            &sprites.walk,
            &sprites.idle,
            &sprites.sit,
            &sprites.sleep,
            &sprites.react,
        ];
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

#[test]
fn rendering_without_flip_reproduces_the_frame() {
    for (_, frames) in all_animations() {
        for frame in frames {
            let mut buffer = vec![0u32; SIDE * SIDE];
            draw_frame(&mut buffer, SIDE, &frame, false);
            assert_eq!(buffer, frame);
        }
    }
}

#[test]
fn rendering_with_flip_mirrors_every_row() {
    for (_, frames) in all_animations() {
        for frame in frames {
            let mut buffer = vec![0u32; SIDE * SIDE];
            draw_frame(&mut buffer, SIDE, &frame, true);

            for y in 0..SIDE {
                for x in 0..SIDE {
                    assert_eq!(buffer[y * SIDE + x], frame[y * SIDE + (SIDE - 1 - x)]);
                }
            }
        }
    }
}
