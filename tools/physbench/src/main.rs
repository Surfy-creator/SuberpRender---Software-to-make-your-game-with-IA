//! Decision D4 bench (docs/04): the criterion #1 scene (10 000 cubes in 25 x 25 x 16 layers,
//! lowest 3 m above a ground whose top is y = 0), 600 fixed steps at 60 Hz, no rendering.
//! `cargo run --release -- avian` or `-- rapier` from this folder (own workspace: Rapier stays
//! out of the engine's dependency tree).
//! `THREADS=4` gives Bevy the pools of a 4-thread CPU; pair it with `RAYON_NUM_THREADS=4` (parry and
//! Rapier use rayon) and a 4-CPU affinity mask to approach a small PC (docs/04, S1b).
//! `SUBSTEPS=n` sets Avian's substep count (default 6).

use bevy::{prelude::*, time::TimeUpdateStrategy};
use std::time::{Duration, Instant};

const N: usize = 10_000;
/// 1 m thick ground, top at y = 0 (same scene as `s1_demo`).
const GROUND: Transform = Transform::from_xyz(0.0, -0.5, 0.0);
fn positions() -> impl Iterator<Item = Vec3> {
    (0..N).map(|i| {
        let (x, z, y) = (i % 25, (i / 25) % 25, i / 625);
        Vec3::new(
            x as f32 * 1.1 - 13.0,
            3.5 + y as f32 * 1.5,
            z as f32 * 1.1 - 13.0,
        )
    })
}

fn app() -> App {
    let mut a = App::new();
    let mut minimal = MinimalPlugins.build();
    if let Some(n) = std::env::var("THREADS").ok().and_then(|v| v.parse().ok()) {
        minimal = minimal.set(TaskPoolPlugin {
            task_pool_options: TaskPoolOptions::with_num_threads(n),
        });
    }
    a.add_plugins((
        minimal,
        TransformPlugin,
        bevy::asset::AssetPlugin::default(),
        bevy::mesh::MeshPlugin,
    ))
    .insert_resource(Time::<Fixed>::from_hz(60.0))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / 60.0,
    )));
    a
}

fn avian() -> App {
    use avian3d::prelude::*;
    let mut a = app();
    a.add_plugins(PhysicsPlugins::default());
    if let Some(n) = std::env::var("SUBSTEPS").ok().and_then(|v| v.parse().ok()) {
        a.insert_resource(SubstepCount(n));
    }
    let w = a.world_mut();
    w.spawn((
        GROUND,
        RigidBody::Static,
        Collider::cuboid(200.0, 1.0, 200.0),
    ));
    for p in positions() {
        w.spawn((
            Transform::from_translation(p),
            RigidBody::Dynamic,
            Collider::cuboid(1.0, 1.0, 1.0),
        ));
    }
    a
}

fn rapier() -> App {
    use bevy_rapier3d::prelude::*;
    let mut a = app();
    a.add_plugins(RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule())
        .insert_resource(TimestepMode::Fixed {
            dt: 1.0 / 60.0,
            substeps: 1,
        });
    let w = a.world_mut();
    w.spawn((GROUND, Collider::cuboid(100.0, 0.5, 100.0)));
    for p in positions() {
        w.spawn((
            Transform::from_translation(p),
            RigidBody::Dynamic,
            Collider::cuboid(0.5, 0.5, 0.5),
        ));
    }
    a
}

fn main() {
    let which = std::env::args().nth(1).unwrap_or_default();
    let mut a = if which == "rapier" { rapier() } else { avian() };
    a.finish();
    a.cleanup();
    let mut ms: Vec<f64> = (0..600)
        .map(|_| {
            let t = Instant::now();
            a.update();
            t.elapsed().as_secs_f64() * 1e3
        })
        .collect();
    let chunks: Vec<String> = ms
        .chunks(100)
        .map(|c| format!("{:.1}", c.iter().sum::<f64>() / 100.0))
        .collect();
    let mut q = a.world_mut().query::<&Transform>();
    let ys: Vec<f32> = q.iter(a.world()).map(|t| t.translation.y).collect();
    let low = ys.iter().filter(|y| **y < 3.0).count();
    println!(
        "  mean ms per 100 frames: {chunks:?}  bodies y<3m: {low}/{}",
        ys.len()
    );
    let sum: f64 = ms.iter().sum();
    ms.sort_by(f64::total_cmp);
    println!(
        "{which}: p50 {:.2} ms  p99 {:.2} ms  mean {:.2} ms  ({} frames)",
        ms[300],
        ms[594],
        sum / 600.0,
        ms.len()
    );
}
