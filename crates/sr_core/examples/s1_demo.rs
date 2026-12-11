//! S1 demo: 10 000 cubes drop onto a ground under a shadow-casting sun (docs/04 scenario).
//! `SR_FRAMES=600 cargo run --release -p sr_core --example s1_demo` measures every frame from the
//! spawn until all bodies sleep, then 600 more, and prints both phases with the frames over the
//! 60 FPS budget. Variants (docs/04, S1b): `SR_THREADS=4` thread pools of a 4-thread CPU,
//! `SR_CUBES=2500` fewer cubes, `SR_SHADOWS=0` sun without shadow maps, `SR_CASCADES=2` fewer
//! shadow cascades (Bevy default 4).

use bevy::{
    diagnostic::FrameCount,
    light::{CascadeShadowConfig, CascadeShadowConfigBuilder},
    prelude::*,
};
use sr_core::{
    Socle,
    physics::{PhysicsBrick, prelude::*},
    shadows::{ShadowSettings, ShadowsBrick, Sun},
};

/// Cubes in the criterion #1 scene; `SR_CUBES` overrides it.
const CUBES: usize = 10_000;
/// Cubes spawn after this many frames, so shader compilation is not counted as physics.
const WARMUP_FRAMES: u32 = 60;
/// Frame budget at 60 FPS.
const BUDGET_MS: f32 = 1000.0 / 60.0;
/// The run stops here even if some bodies never fall asleep.
const MAX_SECONDS: f32 = 120.0;

#[derive(Resource)]
struct Measure {
    /// Frames to record once every body is asleep.
    settled_frames: usize,
    /// One entry per frame from the spawn: (frame time in ms, any dynamic body awake).
    frames: Vec<(f32, bool)>,
    asleep: usize,
}

/// Number of cubes this run spawns.
#[derive(Resource)]
struct Cubes(usize);

/// Reads an optional positive integer from the environment; exits on a malformed value.
fn positive_env(name: &str) -> Option<usize> {
    let v = std::env::var(name).ok()?;
    match v.parse::<usize>() {
        Ok(n) if n > 0 => Some(n),
        _ => {
            eprintln!("{name} must be a positive integer, got {v:?}");
            std::process::exit(2);
        }
    }
}

fn main() -> AppExit {
    let limit = positive_env("SR_FRAMES");
    let mut plugins = Socle {
        title: "SuperbRender — S1".into(),
        vsync: limit.is_none(),
    }
    .plugins();
    // `SR_THREADS=4` gives Bevy the thread pools of a 4-thread CPU (the cores stay this machine's).
    if let Some(threads) = positive_env("SR_THREADS") {
        plugins = plugins.set(TaskPoolPlugin {
            task_pool_options: TaskPoolOptions::with_num_threads(threads),
        });
    }
    let mut app = App::new();
    app.add_plugins((plugins, ShadowsBrick::default(), PhysicsBrick))
        .insert_resource(Time::<Fixed>::from_hz(60.0))
        .insert_resource(Cubes(positive_env("SR_CUBES").unwrap_or(CUBES)))
        .add_systems(Startup, setup_scene)
        .add_systems(
            Update,
            spawn_cubes.run_if(|f: Res<FrameCount>| f.0 == WARMUP_FRAMES),
        );
    if std::env::var("SR_SHADOWS").as_deref() == Ok("0") {
        app.add_systems(PostStartup, disable_shadows);
    }
    if let Some(cascades) = positive_env("SR_CASCADES") {
        app.add_systems(
            PostStartup,
            move |suns: Query<(&mut DirectionalLight, &mut CascadeShadowConfig), With<Sun>>| {
                set_cascades(suns, cascades)
            },
        );
    }
    if let Some(settled_frames) = limit {
        app.insert_resource(Measure {
            settled_frames,
            frames: Vec::new(),
            asleep: 0,
        })
        .add_systems(
            Update,
            measure.run_if(|f: Res<FrameCount>| f.0 > WARMUP_FRAMES),
        );
    }
    app.run()
}

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-45.0, 35.0, 45.0).looking_at(Vec3::new(0.0, 8.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(200.0, 1.0, 200.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.35, 0.4, 0.35))),
        Transform::from_xyz(0.0, -0.5, 0.0),
        RigidBody::Fixed,
        Collider::cuboid(100.0, 0.5, 100.0),
    ));
}

/// Measurement variant: the brick's sun keeps shining but casts no shadow.
fn disable_shadows(mut suns: Query<&mut DirectionalLight, With<Sun>>) {
    for mut light in &mut suns {
        light.shadow_maps_enabled = false;
    }
}

/// Measurement variant: shadows on, same distance as the brick, `cascades` cascades.
fn set_cascades(
    mut suns: Query<(&mut DirectionalLight, &mut CascadeShadowConfig), With<Sun>>,
    cascades: usize,
) {
    for (mut light, mut config) in &mut suns {
        light.shadow_maps_enabled = true;
        *config = CascadeShadowConfigBuilder {
            num_cascades: cascades,
            maximum_distance: ShadowSettings::default().max_distance,
            ..default()
        }
        .build();
    }
}

/// 25 x 25 layers of cubes (16 for 10 000), 0.5 m apart vertically, the lowest 3 m above the ground.
fn spawn_cubes(
    cubes: Res<Cubes>,
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let material = materials.add(Color::srgb(0.85, 0.45, 0.2));
    for i in 0..cubes.0 {
        let (x, z, y) = (i % 25, (i / 25) % 25, i / 625);
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(
                x as f32 * 1.1 - 13.0,
                3.5 + y as f32 * 1.5,
                z as f32 * 1.1 - 13.0,
            ),
            RigidBody::Dynamic,
            Collider::cuboid(0.5, 0.5, 0.5),
        ));
    }
}

fn measure(
    time: Res<Time<Real>>,
    bodies: Query<(&RigidBody, &Sleeping)>,
    window: Single<&Window>,
    mut m: ResMut<Measure>,
    mut exit: MessageWriter<AppExit>,
) {
    let awake = bodies
        .iter()
        .any(|(body, sleep)| *body == RigidBody::Dynamic && !sleep.sleeping);
    m.frames.push((time.delta_secs() * 1000.0, awake));
    m.asleep += usize::from(!awake);
    let timed_out = time.elapsed_secs() > MAX_SECONDS;
    if m.asleep >= m.settled_frames || timed_out {
        println!(
            "compute threads: {} · window {}x{} px · cubes {}",
            bevy::tasks::ComputeTaskPool::get().thread_num(),
            window.physical_width(),
            window.physical_height(),
            bodies
                .iter()
                .filter(|(body, _)| **body == RigidBody::Dynamic)
                .count()
        );
        if timed_out {
            println!(
                "stopped after {MAX_SECONDS} s: {} of {} settled frames",
                m.asleep, m.settled_frames
            );
        }
        report("bodies awake", &m.frames, true);
        report("all asleep  ", &m.frames, false);
        // A script must tell an unfinished measurement from a finished one.
        exit.write(if timed_out {
            AppExit::error()
        } else {
            AppExit::Success
        });
    }
}

/// Prints one phase. Samples are numbered from the spawn: `Time<Real>::delta` read in `Update`
/// is the previous frame's duration, so sample 1 is the spawn frame and sample 2 the first
/// physics step with every body.
fn report(phase: &str, frames: &[(f32, bool)], awake: bool) {
    let samples: Vec<(usize, f32)> = frames
        .iter()
        .enumerate()
        .filter(|(_, f)| f.1 == awake)
        .map(|(i, f)| (i + 1, f.0))
        .collect();
    let Some(&(worst_at, worst)) = samples.iter().max_by(|a, b| a.1.total_cmp(&b.1)) else {
        println!("{phase}: no frames");
        return;
    };
    let over: Vec<String> = samples
        .iter()
        .filter(|s| s.1 > BUDGET_MS)
        .map(|s| format!("#{} {:.1} ms", s.0, s.1))
        .collect();
    let mut ms: Vec<f32> = samples.iter().map(|s| s.1).collect();
    ms.sort_by(f32::total_cmp);
    let pct = |p: f32| ms[((ms.len() - 1) as f32 * p) as usize];
    println!(
        "{phase}: {} frames · p50 {:.2} ms · p99 {:.2} ms · worst {worst:.2} ms (sample {worst_at}) · over {BUDGET_MS:.2} ms: {} {:?}",
        ms.len(),
        pct(0.5),
        pct(0.99),
        over.len(),
        &over[..over.len().min(10)]
    );
}
