//! Integration tests: the personalities of the built-in cats shaping what
//! they do over a long time.
//!
//! Every run uses a fixed seed, so the results never change between runs.

use std::collections::HashMap;

use bineka::cats::{self, catalog, CatProfile};
use bineka::config::{FLOOR_MARGIN, SPRITE_SIZE, TICK};
use bineka::sim::{Activity, Pet, Rect, Rng};

const SCREEN: Rect = Rect {
    x: 0.0,
    y: 0.0,
    width: 1366.0,
    height: 768.0,
};
const HOUR_IN_TICKS: u64 = 3600 * 1000 / 80;

fn pet_for(profile: &CatProfile, seed: u64) -> Pet {
    Pet::new(
        SPRITE_SIZE as f32,
        profile.speed,
        profile.personality,
        Rng::new(seed),
    )
}

/// Ticks spent in each activity during one hour.
fn time_budget(profile: &CatProfile, seed: u64) -> HashMap<Activity, u64> {
    let mut pet = pet_for(profile, seed);
    let mut spent = HashMap::new();
    for _ in 0..HOUR_IN_TICKS {
        pet.tick(TICK, SCREEN, FLOOR_MARGIN);
        *spent.entry(pet.activity()).or_insert(0) += 1;
    }
    spent
}

fn share(spent: &HashMap<Activity, u64>, activity: Activity) -> f64 {
    *spent.get(&activity).unwrap_or(&0) as f64 / HOUR_IN_TICKS as f64
}

#[test]
fn every_cat_does_every_activity_during_an_hour() {
    for profile in catalog() {
        let spent = time_budget(profile, 7);
        for activity in Activity::ALL {
            if profile.personality.weight(activity) == 0 {
                assert_eq!(spent.get(&activity), None, "{}", profile.name);
                continue;
            }
            assert!(
                spent.get(&activity).copied().unwrap_or(0) > 0,
                "{} never did {activity:?}",
                profile.name
            );
        }
    }
}

#[test]
fn the_lazy_cat_sleeps_the_most_and_the_playful_cat_the_least() {
    let mango = share(
        &time_budget(cats::find("mango").unwrap(), 7),
        Activity::Sleep,
    );
    let snow = share(
        &time_budget(cats::find("snow").unwrap(), 7),
        Activity::Sleep,
    );
    let shadow = share(
        &time_budget(cats::find("shadow").unwrap(), 7),
        Activity::Sleep,
    );

    assert!(
        shadow > snow && snow > mango,
        "sleep shares: {shadow:.2} {snow:.2} {mango:.2}"
    );
}

#[test]
fn the_playful_cat_walks_the_most_and_the_lazy_cat_the_least() {
    let mango = share(
        &time_budget(cats::find("mango").unwrap(), 7),
        Activity::Walk,
    );
    let snow = share(&time_budget(cats::find("snow").unwrap(), 7), Activity::Walk);
    let shadow = share(
        &time_budget(cats::find("shadow").unwrap(), 7),
        Activity::Walk,
    );

    assert!(
        mango > snow && snow > shadow,
        "walk shares: {mango:.2} {snow:.2} {shadow:.2}"
    );
}

#[test]
fn the_personality_holds_for_other_seeds_too() {
    for seed in [1, 2, 3, 99, 12345] {
        let shadow = share(
            &time_budget(cats::find("shadow").unwrap(), seed),
            Activity::Sleep,
        );
        let mango = share(
            &time_budget(cats::find("mango").unwrap(), seed),
            Activity::Sleep,
        );
        assert!(shadow > mango, "seed {seed}: {shadow:.2} vs {mango:.2}");
    }
}

#[test]
fn activities_follow_the_natural_order() {
    for profile in catalog() {
        let mut pet = pet_for(profile, 5);
        let mut last = pet.activity();

        for _ in 0..HOUR_IN_TICKS {
            pet.tick(TICK, SCREEN, FLOOR_MARGIN);
            let now = pet.activity();
            if now != last {
                assert!(
                    last.successors().contains(&now),
                    "{}: {last:?} -> {now:?} is not allowed",
                    profile.name
                );
                last = now;
            }
        }
    }
}

#[test]
fn a_pet_only_moves_while_it_is_walking() {
    let mut pet = pet_for(cats::find("snow").unwrap(), 9);
    for _ in 0..HOUR_IN_TICKS {
        let x = pet.x();
        let update = pet.tick(TICK, SCREEN, FLOOR_MARGIN);
        if update.moved {
            assert_eq!(pet.activity(), Activity::Walk);
        } else if pet.activity() != Activity::Walk {
            assert_eq!(pet.x(), x);
        }
    }
}

#[test]
fn the_same_seed_always_gives_the_same_life() {
    let run = |seed: u64| -> Vec<(i32, Activity)> {
        let mut pet = pet_for(cats::find("mango").unwrap(), seed);
        (0..2_000)
            .map(|_| {
                pet.tick(TICK, SCREEN, FLOOR_MARGIN);
                (pet.x() as i32, pet.activity())
            })
            .collect()
    };

    assert_eq!(run(42), run(42));
    assert_ne!(run(42), run(43));
}

#[test]
fn poking_a_sleeping_cat_wakes_it_up_and_other_cats_are_not_affected() {
    let mut sleeper = pet_for(cats::find("shadow").unwrap(), 11);
    while sleeper.activity() != Activity::Sleep {
        sleeper.tick(TICK, SCREEN, FLOOR_MARGIN);
    }
    assert!(sleeper.wake_up());
    assert_eq!(sleeper.activity(), Activity::Sit);

    let mut walker = pet_for(cats::find("mango").unwrap(), 11);
    assert_eq!(walker.activity(), Activity::Walk);
    assert!(!walker.wake_up());
    assert_eq!(walker.activity(), Activity::Walk);
}
