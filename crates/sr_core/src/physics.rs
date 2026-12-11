//! Brick 2 — physics, on Avian (decision D4: lower step time once bodies settle, ECS-native).
//! Physics steps on the app's fixed timestep (`Time<Fixed>`, Bevy default 64 Hz); the brick
//! leaves that rate to the game.

use avian3d::prelude::*;
use bevy::prelude::*;

/// Re-exports games use to add bodies and colliders.
pub mod prelude {
    pub use avian3d::prelude::{Collider, Gravity, RigidBody, Sleeping};
}

/// Fixed-step physics with interpolated rendering.
pub struct PhysicsBrick;

impl Plugin for PhysicsBrick {
    fn build(&self, app: &mut App) {
        app.add_plugins(
            PhysicsPlugins::default().set(PhysicsInterpolationPlugin::interpolate_all()),
        );
    }
}
