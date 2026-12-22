//! Performance benchmarks for the hot paths of the engine.
//!
//! Run with `cargo bench`. The numbers are mainly useful for spotting
//! regressions between commits on the same machine.

use std::hint::black_box;
use std::time::Duration;

use bineka::assets;
use bineka::config::{FLOOR_MARGIN, PICKER_SIZE, SPRITE_SIZE, TICK, WALK_FRAME, WALK_SPEED};
use bineka::render::draw_frame;
use bineka::sim::{Animation, Behavior, Cat, Personality, Pet, Rect, Rng};
use bineka::ui::Picker;
use criterion::{criterion_group, criterion_main, Criterion};

const SIDE: usize = SPRITE_SIZE as usize;

fn bench_cat_walk(c: &mut Criterion) {
    let screen = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    let mut cat = Cat::new(SPRITE_SIZE as f32, WALK_SPEED);

    c.bench_function("cat_walk_one_tick", |b| {
        b.iter(|| cat.walk(black_box(TICK.as_secs_f32()), screen, FLOOR_MARGIN))
    });
}

fn bench_pet_tick(c: &mut Criterion) {
    let screen = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    let personality = Personality {
        walk: 5,
        idle: 3,
        sit: 4,
        sleep: 3,
        play: 0,
        stretch: 0,
    };
    let mut pet = Pet::new(SPRITE_SIZE as f32, WALK_SPEED, personality, Rng::new(1));

    c.bench_function("pet_tick_one_tick", |b| {
        b.iter(|| pet.tick(black_box(TICK), screen, FLOOR_MARGIN))
    });
}

fn bench_behavior_advance(c: &mut Criterion) {
    let personality = Personality {
        walk: 5,
        idle: 3,
        sit: 4,
        sleep: 3,
        play: 0,
        stretch: 0,
    };
    let mut rng = Rng::new(1);
    let mut behavior = Behavior::new(personality, &mut rng);

    // A full minute per step forces activity switches, the expensive path.
    c.bench_function("behavior_advance_one_minute", |b| {
        b.iter(|| behavior.advance(black_box(Duration::from_secs(60)), &mut rng))
    });
}

fn bench_animation_advance(c: &mut Criterion) {
    let mut animation = Animation::new(4, WALK_FRAME);

    c.bench_function("animation_advance_one_tick", |b| {
        b.iter(|| animation.advance(black_box(TICK)))
    });
}

fn bench_draw_frame(c: &mut Criterion) {
    let frame = assets::load_sprites("mango").unwrap().idle.remove(0);
    let mut buffer = vec![0u32; SIDE * SIDE];

    c.bench_function("draw_frame_64x64", |b| {
        b.iter(|| draw_frame(&mut buffer, SIDE, black_box(&frame), false))
    });
    c.bench_function("draw_frame_64x64_flipped", |b| {
        b.iter(|| draw_frame(&mut buffer, SIDE, black_box(&frame), true))
    });
}

fn bench_decode_sprites(c: &mut Criterion) {
    c.bench_function("decode_one_cat_at_startup", |b| {
        b.iter(|| black_box(assets::load_sprites(black_box("mango"))))
    });
}

fn bench_picker(c: &mut Criterion) {
    let (width, height) = PICKER_SIZE;
    let mut pixels = vec![0u32; (width * height) as usize];

    c.bench_function("picker_open_window", |b| {
        b.iter(|| black_box(Picker::new(width, height)))
    });

    // Painting reuses the glyph cache, like every redraw after the first.
    let mut picker = Picker::new(width, height);
    picker.paint(&mut pixels);
    c.bench_function("picker_paint_warm", |b| {
        b.iter(|| picker.paint(black_box(&mut pixels)))
    });
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(2));
    targets = bench_cat_walk, bench_pet_tick, bench_behavior_advance, bench_animation_advance, bench_draw_frame, bench_decode_sprites, bench_picker
}
criterion_main!(benches);
