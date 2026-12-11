//! Brick 2 — physics, on Rapier (decision D4, settled in S1b: 7 times cheaper per step than Avian on
//! a 4-core CPU, same stacks left standing). Physics steps on the app's fixed timestep
//! (`Time<Fixed>`, Bevy default 64 Hz), which stays the game's; rendering eases bodies between steps.

use bevy::{
    app::RunFixedMainLoopSystems,
    ecs::{change_detection::Tick, component::RequiredComponentsError, system::SystemChangeTick},
    prelude::*,
};
use bevy_rapier3d::prelude::*;
use bevy_transform_interpolation::{
    RotationEasingState, TransformEasingSystems, TranslationEasingState,
    prelude::{RotationInterpolation, TransformInterpolationPlugin, TranslationInterpolation},
};

/// Re-exports games use to add bodies and colliders.
pub mod prelude {
    pub use bevy_rapier3d::prelude::{Collider, RigidBody, Sleeping};
}

/// Fixed-step physics with interpolated rendering.
pub struct PhysicsBrick;

impl Plugin for PhysicsBrick {
    fn build(&self, app: &mut App) {
        // A game's own Rapier timestep wins. Set before the Rapier plugin, which warns about any
        // mode other than `Fixed` in `FixedUpdate`.
        if !app.world().contains_resource::<TimestepMode>() {
            app.insert_resource(TimestepMode::Fixed {
                dt: Time::<Fixed>::default().timestep().as_secs_f32(),
                substeps: 1,
            });
        }
        app.add_plugins(RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule());
        if !app.is_plugin_added::<TransformInterpolationPlugin>() {
            app.add_plugins(TransformInterpolationPlugin::default());
        }
        app.add_systems(
            FixedUpdate,
            follow_fixed_timestep.before(PhysicsSet::StepSimulation),
        )
        .add_systems(
            FixedLast,
            skip_easing_at_rest.after(TransformEasingSystems::UpdateEnd),
        )
        .init_resource::<EasedAt>()
        .add_systems(
            RunFixedMainLoop,
            (
                keep_teleports.in_set(RunFixedMainLoopSystems::BeforeFixedMainLoop),
                note_ease
                    .after(TransformEasingSystems::Ease)
                    .in_set(RunFixedMainLoopSystems::AfterFixedMainLoop),
            ),
        );
        // Every body reports whether it sleeps, and is eased between steps (its scale never moves).
        // `try_`: a body spawned before the brick, or a game registering the same, must not panic.
        // A refused registration applies to no body at all, hence the warning.
        for registered in [
            app.try_register_required_components::<RigidBody, Sleeping>(),
            app.try_register_required_components::<RigidBody, TranslationInterpolation>(),
            app.try_register_required_components::<RigidBody, RotationInterpolation>(),
        ] {
            match registered {
                // Already required: the game asked for the same.
                Ok(()) | Err(RequiredComponentsError::DuplicateRegistration(..)) => {}
                Err(error @ RequiredComponentsError::ArchetypeExists(_)) => {
                    warn!("PhysicsBrick: {error}; add the brick before spawning bodies");
                }
                Err(error) => warn!("PhysicsBrick: {error}"),
            }
        }
    }
}

/// Rapier advances by a fixed `dt` per step: keep it equal to the game's fixed timestep.
fn follow_fixed_timestep(time: Res<Time<Fixed>>, mut mode: ResMut<TimestepMode>) {
    if let TimestepMode::Fixed { dt, .. } = mode.as_mut() {
        *dt = time.timestep().as_secs_f32();
    }
}

/// A fixed or sleeping body does not move, so it is not eased: easing rewrites every eased
/// transform each frame, which cost 0.6 ms per frame and 2.3 ms per step with 10 000 resting cubes
/// (docs/04). Clearing the end pose stops the easing and leaves the transform on its simulated
/// pose; the crate's opt-out markers would do the same, but moving 10 000 entities to a new
/// archetype when they fall asleep together cost a 16 ms frame.
fn skip_easing_at_rest(
    mut bodies: Query<(
        &RigidBody,
        &Sleeping,
        &mut TranslationEasingState,
        &mut RotationEasingState,
    )>,
) {
    for (body, sleep, mut translation, mut rotation) in &mut bodies {
        if *body == RigidBody::Fixed || sleep.sleeping {
            translation.end = None;
            rotation.end = None;
        }
    }
}

/// When the last ease ran: a transform changed after it was changed by the game.
#[derive(Resource, Default)]
struct EasedAt(Tick);

fn note_ease(mut eased: ResMut<EasedAt>, tick: SystemChangeTick) {
    eased.0 = tick.this_run();
}

/// A pose the game wrote over an eased body (a teleport) must survive. Before the fixed steps, the
/// body still holds last frame's eased pose, and the crate checks for game writes only after the
/// steps: by then the first step has put the eased end pose back, and Rapier never sees the move.
/// So this runs before the steps, on bodies the game changed since the ease. A pose other than the
/// eased one (`Time<Fixed>`'s overstep has not moved since) is a teleport: easing stops. The same
/// pose (a touch that moves nothing) goes to the end pose the next step starts from anyway, which
/// the crate's own check also takes for no move, also on frames with no step. Translation and
/// rotation are judged apart: turning a body does not send it back to its eased position.
fn keep_teleports(
    time: Res<Time<Fixed>>,
    eased: Res<EasedAt>,
    tick: SystemChangeTick,
    mut bodies: Query<
        (
            &mut Transform,
            &mut TranslationEasingState,
            &mut RotationEasingState,
        ),
        Changed<Transform>,
    >,
) {
    let overstep = time.overstep_fraction();
    bodies
        .par_iter_mut()
        .for_each(|(mut transform, mut translation, mut rotation)| {
            if !transform
                .last_changed()
                .is_newer_than(eased.0, tick.this_run())
            {
                return; // last written by the ease itself
            }
            if let (Some(start), Some(end)) = (translation.start, translation.end) {
                if transform.translation == start.lerp(end, overstep) {
                    transform.translation = end;
                } else {
                    *translation = TranslationEasingState::default();
                }
            }
            if let (Some(start), Some(end)) = (rotation.start, rotation.end) {
                if transform.rotation == start.slerp(end, overstep) {
                    transform.rotation = end;
                } else {
                    *rotation = RotationEasingState::default();
                }
            }
        });
}
