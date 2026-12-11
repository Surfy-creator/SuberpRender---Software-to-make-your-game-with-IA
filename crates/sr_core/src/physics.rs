//! Brick 2 — physics, on Rapier (decision D4, settled in S1b: 7 times cheaper per step than Avian on
//! a 4-core CPU, same stacks left standing). Physics steps on the app's fixed timestep
//! (`Time<Fixed>`, Bevy default 64 Hz), which stays the game's; rendering eases bodies between steps.

use bevy::prelude::*;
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
        // Inserted before the Rapier plugin, which warns about any other mode in `FixedUpdate`.
        app.insert_resource(TimestepMode::Fixed {
            dt: Time::<Fixed>::default().timestep().as_secs_f32(),
            substeps: 1,
        })
        .add_plugins((
            RapierPhysicsPlugin::<NoUserData>::default().in_fixed_schedule(),
            TransformInterpolationPlugin::default(),
        ))
        .add_systems(
            FixedUpdate,
            follow_fixed_timestep.before(PhysicsSet::StepSimulation),
        )
        .add_systems(
            FixedLast,
            skip_easing_at_rest.after(TransformEasingSystems::UpdateEnd),
        );
        // Every body reports whether it sleeps, and is eased between steps (its scale never moves).
        app.register_required_components::<RigidBody, Sleeping>()
            .register_required_components::<RigidBody, TranslationInterpolation>()
            .register_required_components::<RigidBody, RotationInterpolation>();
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
