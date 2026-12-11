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

/// Bricks never touch app-wide resources: those belong to the game (CLAUDE.md).
#[cfg(all(feature = "shadows", feature = "physics"))]
#[test]
fn bricks_leave_app_wide_resources_alone() {
    use bevy::light::GlobalAmbientLight;
    use sr_core::{physics::PhysicsBrick, shadows::ShadowsBrick};
    let mut app = headless_app();
    app.add_plugins((ShadowsBrick::default(), PhysicsBrick));
    app.finish();
    app.cleanup();
    app.update();

    let fixed = app.world().resource::<Time<Fixed>>().timestep();
    assert_eq!(fixed, Time::<Fixed>::default().timestep());
    assert!(app.world().get_resource::<GlobalAmbientLight>().is_none());
}

/// Drops a 1 m cube from 5 m onto a ground, with physics stepping at `hz` while frames run at
/// 60 Hz. Returns the app, the ground and the cube.
#[cfg(feature = "physics")]
fn drop_cube(hz: f64) -> (App, Entity, Entity) {
    use sr_core::physics::{PhysicsBrick, prelude::*};
    let mut app = headless_app();
    app.add_plugins(PhysicsBrick)
        .insert_resource(Time::<Fixed>::from_hz(hz));
    let ground = app
        .world_mut()
        .spawn((
            Transform::from_xyz(0.0, -0.5, 0.0),
            RigidBody::Fixed,
            Collider::cuboid(10.0, 0.5, 10.0),
        ))
        .id();
    let cube = app
        .world_mut()
        .spawn((
            Transform::from_xyz(0.0, 5.0, 0.0),
            RigidBody::Dynamic,
            Collider::cuboid(0.5, 0.5, 0.5),
        ))
        .id();
    app.finish();
    app.cleanup();
    (app, ground, cube)
}

/// The cube falls at the right speed whatever the game's fixed rate, then rests on the ground and
/// falls asleep (a body moved back by the rendering ease would be woken at every step).
#[cfg(feature = "physics")]
fn cube_falls_rests_and_sleeps(hz: f64) {
    use sr_core::physics::prelude::Sleeping;
    let (mut app, ground, cube) = drop_cube(hz);
    for _ in 0..30 {
        app.update(); // 0.5 s: free fall puts the cube near y = 5 - 9.81 * 0.5² / 2 = 3.77
    }
    let y = app.world().get::<Transform>(cube).unwrap().translation.y;
    assert!(
        (y - 3.77).abs() < 0.25,
        "{hz} Hz: y = {y} after 0.5 s, expected about 3.77"
    );

    for _ in 0..270 {
        app.update(); // 5 s in all
    }
    let y = app.world().get::<Transform>(cube).unwrap().translation.y;
    assert!(
        (y - 0.5).abs() < 0.05,
        "{hz} Hz: cube should rest at y≈0.5, got {y}"
    );
    assert!(
        app.world().get::<Sleeping>(cube).unwrap().sleeping,
        "{hz} Hz: the resting cube should be asleep"
    );

    // Nothing rewrites a resting body's transform (no easing, no propagation, no wake-up).
    let changed = |app: &App, body: Entity| {
        app.world()
            .entity(body)
            .get_ref::<Transform>()
            .unwrap()
            .last_changed()
    };
    let before = [changed(&app, cube), changed(&app, ground)];
    for _ in 0..60 {
        app.update();
    }
    assert_eq!(
        [changed(&app, cube), changed(&app, ground)],
        before,
        "{hz} Hz: a resting transform was rewritten [cube, ground]"
    );
}

#[cfg(feature = "physics")]
#[test]
fn physics_brick_drops_a_cube_onto_the_ground() {
    cube_falls_rests_and_sleeps(64.0); // Bevy's default fixed rate
}

#[cfg(feature = "physics")]
#[test]
fn physics_brick_follows_the_games_fixed_rate() {
    cube_falls_rests_and_sleeps(30.0);
}

/// A game moves a falling (awake) body by writing its transform, as a respawn does: the body must
/// end up there, not be put back by the rendering ease, whatever the fixed rate.
#[cfg(feature = "physics")]
#[test]
fn physics_brick_keeps_a_teleport_of_an_awake_body() {
    for hz in [30.0, 60.0, 64.0] {
        let (mut app, _, cube) = drop_cube(hz);
        for _ in 0..15 {
            app.update(); // 0.25 s: still falling
        }
        app.world_mut()
            .get_mut::<Transform>(cube)
            .unwrap()
            .translation = Vec3::new(5.0, 5.0, 0.0);
        for _ in 0..10 {
            app.update();
        }
        let at = app.world().get::<Transform>(cube).unwrap().translation;
        assert!(
            (at.x - 5.0).abs() < 0.01 && at.y > 4.0,
            "{hz} Hz: the teleported cube should fall from (5, 5), got {at}"
        );
    }
}

/// A game that already eases transforms, or spawned a body first, can still add the brick.
#[cfg(feature = "physics")]
#[test]
fn physics_brick_joins_an_app_that_already_eases_and_has_bodies() {
    use bevy_transform_interpolation::prelude::TransformInterpolationPlugin;
    use sr_core::physics::{PhysicsBrick, prelude::*};
    let mut app = headless_app();
    app.add_plugins(TransformInterpolationPlugin::default());
    app.world_mut().spawn((
        Transform::default(),
        RigidBody::Dynamic,
        Collider::ball(0.5),
    ));
    app.add_plugins(PhysicsBrick);
    app.finish();
    app.cleanup();
    app.update();
}
