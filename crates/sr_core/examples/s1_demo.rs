//! S1 demo: 10 000 cubes fall onto a ground under a shadow-casting sun.
//! `SR_FRAMES=600 cargo run --release --example s1_demo` exits after 600 frames and prints frame times.

use bevy::prelude::*;
use sr_core::{
    SocleBrick,
    physics::{PhysicsBrick, prelude::*},
    shadows::ShadowsBrick,
};

const CUBES: usize = 10_000;

#[derive(Resource, Default)]
struct FrameTimes(Vec<f32>);

fn main() {
    let frames: Option<usize> = std::env::var("SR_FRAMES").ok().and_then(|v| v.parse().ok());
    let mut app = App::new();
    app.add_plugins((
        SocleBrick {
            title: "SuperbRender — S1".into(),
            vsync: frames.is_none(),
        },
        ShadowsBrick::default(),
        PhysicsBrick,
    ))
    .init_resource::<FrameTimes>()
    .add_systems(Startup, setup_scene);
    if let Some(n) = frames {
        app.insert_resource(FrameLimit(n))
            .add_systems(Update, record_and_quit);
    }
    app.run();
}

#[derive(Resource)]
struct FrameLimit(usize);

fn setup_scene(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(-40.0, 30.0, 40.0).looking_at(Vec3::new(0.0, 6.0, 0.0), Vec3::Y),
    ));
    commands.spawn((
        Mesh3d(meshes.add(Cuboid::new(200.0, 1.0, 200.0))),
        MeshMaterial3d(materials.add(Color::srgb(0.35, 0.4, 0.35))),
        Transform::from_xyz(0.0, -0.5, 0.0),
        RigidBody::Static,
        Collider::cuboid(200.0, 1.0, 200.0),
    ));
    let cube = meshes.add(Cuboid::new(1.0, 1.0, 1.0));
    let material = materials.add(Color::srgb(0.85, 0.45, 0.2));
    for i in 0..CUBES {
        let (x, z, y) = (i % 25, (i / 25) % 25, i / 625);
        commands.spawn((
            Mesh3d(cube.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(
                x as f32 * 1.1 - 13.0,
                0.6 + y as f32 * 1.1,
                z as f32 * 1.1 - 13.0,
            ),
            RigidBody::Dynamic,
            Collider::cuboid(1.0, 1.0, 1.0),
        ));
    }
}

fn record_and_quit(
    time: Res<Time<Real>>,
    limit: Res<FrameLimit>,
    mut times: ResMut<FrameTimes>,
    mut exit: MessageWriter<AppExit>,
) {
    times.0.push(time.delta_secs() * 1000.0);
    if times.0.len() < limit.0 {
        return;
    }
    let per_100: Vec<String> = times
        .0
        .chunks(20)
        .map(|c| format!("{:.1}", c.iter().sum::<f32>() / c.len() as f32))
        .collect();
    println!("mean ms per 20 frames: {}", per_100.join(" · "));
    let mut sorted = times.0[10..].to_vec(); // skip the first frames (pipeline compilation)
    sorted.sort_by(f32::total_cmp);
    let pct = |p: f32| sorted[((sorted.len() - 1) as f32 * p) as usize];
    println!(
        "frames {} · p50 {:.2} ms · p99 {:.2} ms · worst {:.2} ms",
        sorted.len(),
        pct(0.5),
        pct(0.99),
        pct(1.0)
    );
    exit.write(AppExit::Success);
}
