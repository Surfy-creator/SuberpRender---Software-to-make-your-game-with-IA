//! Headless tests of the S1 bricks (no window, no GPU: they run in CI).

#![cfg(any(feature = "shadows", feature = "physics"))]

use bevy::{prelude::*, time::TimeUpdateStrategy};
use std::time::Duration;

fn headless_app() -> App {
    let mut app = App::new();
    app.add_plugins((
        MinimalPlugins,
        TransformPlugin,
        bevy::asset::AssetPlugin::default(),
    ))
    .insert_resource(TimeUpdateStrategy::ManualDuration(Duration::from_secs_f64(
        1.0 / 60.0,
    )));
    app
}

#[cfg(feature = "shadows")]
#[test]
fn shadows_brick_spawns_one_shadow_casting_sun() {
    use bevy::light::CascadeShadowConfig;
    use sr_core::shadows::{ShadowSettings, ShadowsBrick, Sun};
    let mut app = headless_app();
    app.add_plugins(ShadowsBrick(ShadowSettings {
        max_distance: 50.0,
        illuminance: 1234.0,
    }));
    app.update();

    let world = app.world_mut();
    let suns: Vec<(&DirectionalLight, &CascadeShadowConfig)> = world
        .query_filtered::<(&DirectionalLight, &CascadeShadowConfig), With<Sun>>()
        .iter(world)
        .collect();
    assert_eq!(suns.len(), 1);
    let (light, cascades) = suns[0];
    assert!(light.shadow_maps_enabled);
    assert_eq!(light.illuminance, 1234.0);
    assert_eq!(cascades.bounds.last().copied(), Some(50.0));
}

#[cfg(feature = "physics")]
#[test]
fn physics_brick_drops_a_cube_onto_the_ground() {
    use sr_core::physics::{PhysicsBrick, prelude::*};
    let mut app = headless_app();
    app.add_plugins(PhysicsBrick);
    app.world_mut().spawn((
        Transform::from_xyz(0.0, -0.5, 0.0),
        RigidBody::Static,
        Collider::cuboid(20.0, 1.0, 20.0),
    ));
    let cube = app
        .world_mut()
        .spawn((
            Transform::from_xyz(0.0, 5.0, 0.0),
            RigidBody::Dynamic,
            Collider::cuboid(1.0, 1.0, 1.0),
        ))
        .id();
    app.finish();
    app.cleanup();

    for _ in 0..180 {
        app.update(); // 3 s of simulated time
    }

    let y = app.world().get::<Transform>(cube).unwrap().translation.y;
    assert!(
        (y - 0.5).abs() < 0.05,
        "cube should rest on the ground at y≈0.5, got {y}"
    );
}
