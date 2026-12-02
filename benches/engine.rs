//! Performance benchmarks for the hot paths of the engine.
//!
//! Run with `cargo bench`. The numbers are mainly useful for spotting
//! regressions between commits on the same machine.

use std::hint::black_box;
use std::time::Duration;

use criterion::{criterion_group, criterion_main, Criterion};
use desktop_cat::assets;
use desktop_cat::config::{FLOOR_MARGIN, SPRITE_SIZE, TICK, WALK_FRAME, WALK_SPEED};
use desktop_cat::render::draw_frame;
use desktop_cat::sim::{Animation, Cat, Rect};

const SIDE: usize = SPRITE_SIZE as usize;

fn bench_cat_update(c: &mut Criterion) {
    let screen = Rect::new(0.0, 0.0, 1920.0, 1080.0);
    let mut cat = Cat::new(SPRITE_SIZE as f32, WALK_SPEED);

    c.bench_function("cat_update_one_tick", |b| {
        b.iter(|| cat.update(black_box(TICK.as_secs_f32()), screen, FLOOR_MARGIN))
    });
}

fn bench_animation_advance(c: &mut Criterion) {
    let mut animation = Animation::new(4, WALK_FRAME);

    c.bench_function("animation_advance_one_tick", |b| {
        b.iter(|| animation.advance(black_box(TICK)))
    });
}

fn bench_draw_frame(c: &mut Criterion) {
    let frame = assets::walk_frames().remove(0);
    let mut buffer = vec![0u32; SIDE * SIDE];

    c.bench_function("draw_frame_64x64", |b| {
        b.iter(|| draw_frame(&mut buffer, SIDE, black_box(&frame), false))
    });
    c.bench_function("draw_frame_64x64_flipped", |b| {
        b.iter(|| draw_frame(&mut buffer, SIDE, black_box(&frame), true))
    });
}

fn bench_decode_sprites(c: &mut Criterion) {
    c.bench_function("decode_walk_sprites_at_startup", |b| {
        b.iter(|| black_box(assets::walk_frames()))
    });
}

criterion_group! {
    name = benches;
    config = Criterion::default()
        .warm_up_time(Duration::from_millis(500))
        .measurement_time(Duration::from_secs(2));
    targets = bench_cat_update, bench_animation_advance, bench_draw_frame, bench_decode_sprites
}
criterion_main!(benches);
