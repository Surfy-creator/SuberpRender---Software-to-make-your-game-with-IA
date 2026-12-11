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

/// A game system that marks a body's transform changed without moving it (a generic "touch")
/// changes nothing: the body falls as fast as an untouched one, and sleeps once at rest.
#[cfg(feature = "physics")]
#[test]
fn physics_brick_ignores_a_touch_that_does_not_move_a_body() {
    use sr_core::physics::prelude::{RigidBody, Sleeping};
    fn touch(mut bodies: Query<&mut Transform, With<RigidBody>>) {
        for mut transform in &mut bodies {
            transform.set_changed();
        }
    }
    for hz in [30.0, 60.0, 64.0] {
        let (mut free, _, free_cube) = drop_cube(hz);
        let (mut touched, _, touched_cube) = drop_cube(hz);
        touched.add_systems(Update, touch);
        for _ in 0..30 {
            free.update();
            touched.update();
        }
        let y = |app: &App, cube| app.world().get::<Transform>(cube).unwrap().translation.y;
        let (free_y, touched_y) = (y(&free, free_cube), y(&touched, touched_cube));
        assert!(
            (free_y - touched_y).abs() < 1e-4,
            "{hz} Hz: touched cube at y = {touched_y}, untouched at {free_y}"
        );
        for _ in 0..400 {
            touched.update();
        }
        assert!(
            touched
                .world()
                .get::<Sleeping>(touched_cube)
                .unwrap()
                .sleeping,
            "{hz} Hz: the touched cube never fell asleep (y = {})",
            y(&touched, touched_cube)
        );
    }
}

/// A game that only turns a falling body keeps its turn, and the body falls as fast as an
/// untouched one (turning it must not send it back to its eased, past position).
#[cfg(feature = "physics")]
#[test]
fn physics_brick_keeps_a_turn_without_moving_the_body() {
    use sr_core::physics::prelude::RigidBody;
    fn turn(mut bodies: Query<&mut Transform, With<RigidBody>>) {
        for mut transform in &mut bodies {
            if transform.translation.y > 0.0 {
                transform.rotate_y(0.01); // the cube, not the ground
            }
        }
    }
    for hz in [30.0, 60.0, 64.0] {
        let (mut free, _, free_cube) = drop_cube(hz);
        let (mut turned, _, turned_cube) = drop_cube(hz);
        turned.add_systems(Update, turn);
        for _ in 0..30 {
            free.update();
            turned.update();
        }
        let pose = |app: &App, cube| *app.world().get::<Transform>(cube).unwrap();
        let (free_pose, turned_pose) = (pose(&free, free_cube), pose(&turned, turned_cube));
        assert!(
            (free_pose.translation.y - turned_pose.translation.y).abs() < 1e-3,
            "{hz} Hz: turned cube at y = {}, untouched at {}",
            turned_pose.translation.y,
            free_pose.translation.y
        );
        let (yaw, _, _) = turned_pose.rotation.to_euler(EulerRot::YXZ);
        assert!(yaw > 0.1, "{hz} Hz: the turn was lost (yaw {yaw})");
    }
}

/// A sleeping body hit by another wakes up, is eased again while it moves (at 30 Hz drawn at
/// 60 FPS it moves on consecutive frames, not only on step frames), then sleeps again.
#[cfg(feature = "physics")]
#[test]
fn physics_brick_wakes_a_sleeping_body_hit_by_another() {
    use sr_core::physics::prelude::*;
    let (mut app, _, low) = drop_cube(30.0);
    for _ in 0..300 {
        app.update();
    }
    let asleep = |app: &App, body| app.world().get::<Sleeping>(body).unwrap().sleeping;
    assert!(asleep(&app, low));
    let top = app
        .world_mut()
        .spawn((
            Transform::from_xyz(0.3, 3.0, 0.0),
            RigidBody::Dynamic,
            Collider::cuboid(0.5, 0.5, 0.5),
        ))
        .id();
    let (mut woke, mut run, mut longest_run) = (false, 0, 0);
    let mut last = *app.world().get::<Transform>(low).unwrap();
    for _ in 0..600 {
        app.update();
        woke |= !asleep(&app, low);
        let now = *app.world().get::<Transform>(low).unwrap();
        run = if now != last { run + 1 } else { 0 };
        longest_run = longest_run.max(run);
        last = now;
    }
    assert!(woke, "the hit body never woke");
    assert!(
        longest_run >= 3,
        "the hit body moved on {longest_run} frames in a row at most: not eased"
    );
    assert!(
        asleep(&app, low) && asleep(&app, top),
        "the stack did not fall asleep again"
    );
}

/// A game that drives a body every frame (a kinematic platform, a dragged prop) leaves it where
/// it last put it, not at a past eased pose; a dynamic body dragged along x still falls.
#[cfg(feature = "physics")]
#[test]
fn physics_brick_keeps_bodies_the_game_drives_every_frame() {
    use sr_core::physics::prelude::*;
    #[derive(Component)]
    struct Driven;
    #[derive(Resource)]
    struct Driving(bool);
    fn drive(driving: Res<Driving>, mut bodies: Query<&mut Transform, With<Driven>>) {
        if driving.0 {
            for mut transform in &mut bodies {
                transform.translation.x += 0.05; // 3 m/s at 60 FPS
            }
        }
    }
    for hz in [30.0, 64.0] {
        for kind in [RigidBody::KinematicPositionBased, RigidBody::Dynamic] {
            let (mut app, _, _) = drop_cube(hz);
            let mut spawn = |z: f32, kind: RigidBody| {
                let at = Transform::from_xyz(0.0, 20.0, z); // high: no landing in this test
                let cube = Collider::cuboid(0.5, 0.5, 0.5);
                app.world_mut().spawn((at, kind, cube)).id()
            };
            let (body, free) = (spawn(3.0, kind), spawn(-3.0, RigidBody::Dynamic));
            app.world_mut().entity_mut(body).insert(Driven);
            app.insert_resource(Driving(true))
                .add_systems(Update, drive);
            for _ in 0..40 {
                app.update();
            }
            let at = |app: &App, body| app.world().get::<Transform>(body).unwrap().translation;
            let (driven_to, free_at) = (at(&app, body), at(&app, free));
            assert!(
                (driven_to.x - 2.0).abs() < 0.01,
                "{hz} Hz {kind:?}: driven to {driven_to}, expected x = 2"
            );
            let expected_y = if kind == RigidBody::Dynamic {
                free_at.y
            } else {
                20.0
            };
            assert!(
                (driven_to.y - expected_y).abs() < 0.3,
                "{hz} Hz {kind:?}: driven to y = {}, expected about {expected_y}",
                driven_to.y
            );
            app.insert_resource(Driving(false));
            for _ in 0..20 {
                app.update();
            }
            assert!(
                (at(&app, body).x - driven_to.x).abs() < 0.01,
                "{hz} Hz {kind:?}: left at {driven_to}, then found at {}",
                at(&app, body)
            );
        }
    }
}

/// Rendering eases a moving body between fixed steps: at 30 Hz drawn at 60 FPS, every frame moves
/// it, also once it has slept and been woken (here by a teleport).
#[cfg(feature = "physics")]
#[test]
fn physics_brick_eases_moving_bodies_between_steps() {
    fn assert_falls_every_frame(app: &mut App, body: Entity, when: &str) {
        let mut last = app.world().get::<Transform>(body).unwrap().translation.y;
        for frame in 0..8 {
            app.update();
            let y = app.world().get::<Transform>(body).unwrap().translation.y;
            assert!(y < last, "{when}, frame {frame}: y went from {last} to {y}");
            last = y;
        }
    }
    let (mut app, _, cube) = drop_cube(30.0);
    for _ in 0..10 {
        app.update();
    }
    assert_falls_every_frame(&mut app, cube, "first fall");
    for _ in 0..300 {
        app.update();
    }
    use sr_core::physics::prelude::Sleeping;
    assert!(app.world().get::<Sleeping>(cube).unwrap().sleeping);
    app.world_mut()
        .get_mut::<Transform>(cube)
        .unwrap()
        .translation = Vec3::new(0.0, 5.0, 0.0);
    for _ in 0..4 {
        app.update();
    }
    assert_falls_every_frame(&mut app, cube, "after waking");
}

/// A game's own Rapier timestep (here 4 substeps) is kept; only its `dt` follows `Time<Fixed>`.
#[cfg(feature = "physics")]
#[test]
fn physics_brick_keeps_a_games_rapier_timestep() {
    use bevy_rapier3d::prelude::TimestepMode;
    use sr_core::physics::PhysicsBrick;
    let mut app = headless_app();
    app.insert_resource(TimestepMode::Fixed {
        dt: 0.5,
        substeps: 4,
    })
    .insert_resource(Time::<Fixed>::from_hz(30.0))
    .add_plugins(PhysicsBrick);
    app.finish();
    app.cleanup();
    for _ in 0..4 {
        app.update();
    }
    match *app.world().resource::<TimestepMode>() {
        TimestepMode::Fixed { dt, substeps } => {
            assert_eq!(substeps, 4);
            assert!((dt - 1.0 / 30.0).abs() < 1e-6, "dt {dt}");
        }
        ref other => panic!("timestep mode replaced: {other:?}"),
    }
}

/// A game that already eases transforms can still add the brick.
#[cfg(feature = "physics")]
#[test]
fn physics_brick_joins_an_app_that_already_eases() {
    use bevy_transform_interpolation::prelude::TransformInterpolationPlugin;
    use sr_core::physics::PhysicsBrick;
    let mut app = headless_app();
    app.add_plugins((TransformInterpolationPlugin::default(), PhysicsBrick));
    app.finish();
    app.cleanup();
    app.update();
}

/// A body spawned before the brick does not make adding it panic (a warning says why bodies are
/// then neither eased nor reported asleep).
#[cfg(feature = "physics")]
#[test]
fn physics_brick_joins_an_app_that_already_has_a_body() {
    use sr_core::physics::{PhysicsBrick, prelude::*};
    let mut app = headless_app();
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
