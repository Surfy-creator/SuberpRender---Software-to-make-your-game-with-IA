//! S1 demo: 10 000 cubes drop onto a ground under a shadow-casting sun (docs/04 scenario).
//! `SR_FRAMES=900 cargo run --release -p sr_core --example s1_demo` exits after 900 frames and
//! prints frame times split into "bodies awake" and "all asleep" phases.

use bevy::{diagnostic::FrameCount, prelude::*};
use sr_core::{
    Socle,
    physics::{PhysicsBrick, prelude::*},
    shadows::ShadowsBrick,
};

const CUBES: usize = 10_000;
/// Cubes spawn after this many frames, so shader compilation is not counted as physics.
const WARMUP_FRAMES: u32 = 60;

#[derive(Resource)]
struct Measure {
    limit: usize,
    awake: Vec<f32>,
    asleep: Vec<f32>,
}

fn main() {
    let limit = match std::env::var("SR_FRAMES") {
        Err(_) => None,
        Ok(v) => match v.parse::<usize>() {
            Ok(n) if n > 0 => Some(n),
            _ => {
                eprintln!("SR_FRAMES must be a positive integer, got {v:?}");
                std::process::exit(2);
            }
        },
    };
    let mut app = App::new();
    app.add_plugins((
        Socle {
            title: "SuperbRender — S1".into(),
            vsync: limit.is_none(),
        }
        .plugins(),
        ShadowsBrick::default(),
        PhysicsBrick,
    ))
    .insert_resource(Time::<Fixed>::from_hz(60.0))
    .add_systems(Startup, setup_scene)
    .add_systems(
        Update,
        spawn_cubes.run_if(|f: Res<FrameCount>| f.0 == WARMUP_FRAMES),
    );
    if let Some(limit) = limit {
        app.insert_resource(Measure {
            limit,
            awake: Vec::new(),
            asleep: Vec::new(),
        })
        .add_systems(
            Update,
            measure.run_if(|f: Res<FrameCount>| f.0 > WARMUP_FRAMES),
        );
    }
    app.run();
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
        RigidBody::Static,
        Collider::cuboid(200.0, 1.0, 200.0),
    ));
}

/// 25 x 25 x 16 cubes, 0.5 m apart vertically, the lowest layer 3 m above the ground.
fn spawn_cubes(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let material = materials.add(Color::srgb(0.85, 0.45, 0.2));
    for i in 0..CUBES {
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
            Collider::cuboid(1.0, 1.0, 1.0),
        ));
    }
}

fn measure(
    time: Res<Time<Real>>,
    bodies: Query<(&RigidBody, Has<Sleeping>)>,
    mut m: ResMut<Measure>,
    mut exit: MessageWriter<AppExit>,
) {
    let ms = time.delta_secs() * 1000.0;
    let any_awake = bodies
        .iter()
        .any(|(body, sleeping)| body.is_dynamic() && !sleeping);
    if any_awake {
        m.awake.push(ms)
    } else {
        m.asleep.push(ms)
    }
    if m.awake.len() + m.asleep.len() >= m.limit {
        report("bodies awake", &m.awake);
        report("all asleep  ", &m.asleep);
        exit.write(AppExit::Success);
    }
}

fn report(phase: &str, times: &[f32]) {
    if times.is_empty() {
        println!("{phase}: no frames");
        return;
    }
    let mut sorted = times.to_vec();
    sorted.sort_by(f32::total_cmp);
    let pct = |p: f32| sorted[((sorted.len() - 1) as f32 * p) as usize];
    println!(
        "{phase}: {} frames · p50 {:.2} ms · p99 {:.2} ms · worst {:.2} ms",
        sorted.len(),
        pct(0.5),
        pct(0.99),
        pct(1.0)
    );
}
