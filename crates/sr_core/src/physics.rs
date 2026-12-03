//! Brick 2 — physics, on Avian (decision D4: lower step time once bodies settle, ECS-native).

use avian3d::prelude::*;
use bevy::prelude::*;

/// Re-exports games use to add bodies and colliders.
pub mod prelude {
    pub use avian3d::prelude::{Collider, Gravity, RigidBody};
}

/// Fixed-step physics at 60 Hz with interpolated rendering.
pub struct PhysicsBrick;

impl Plugin for PhysicsBrick {
    fn build(&self, app: &mut App) {
        app.insert_resource(Time::<Fixed>::from_hz(60.0))
            .add_plugins(
                PhysicsPlugins::default().set(PhysicsInterpolationPlugin::interpolate_all()),
            );
    }
}
