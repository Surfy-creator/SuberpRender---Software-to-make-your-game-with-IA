//! Brick 1 — lights + shadows: a sun with cascaded shadow maps and ambient light.

use bevy::{light::CascadeShadowConfigBuilder, prelude::*};

/// Tunable settings of the shadows brick.
#[derive(Resource, Clone)]
pub struct ShadowSettings {
    /// Distance (m) up to which shadows are drawn.
    pub max_distance: f32,
    pub ambient_brightness: f32,
}

impl Default for ShadowSettings {
    fn default() -> Self {
        Self {
            max_distance: 120.0,
            ambient_brightness: 300.0,
        }
    }
}

/// Spawns one shadow-casting sun at startup.
#[derive(Default)]
pub struct ShadowsBrick(pub ShadowSettings);

/// Marks the sun spawned by the brick.
#[derive(Component)]
pub struct Sun;

impl Plugin for ShadowsBrick {
    fn build(&self, app: &mut App) {
        app.insert_resource(self.0.clone())
            .add_systems(Startup, spawn_sun);
    }
}

fn spawn_sun(mut commands: Commands, settings: Res<ShadowSettings>) {
    commands.insert_resource(GlobalAmbientLight {
        brightness: settings.ambient_brightness,
        ..default()
    });
    commands.spawn((
        Sun,
        DirectionalLight {
            shadow_maps_enabled: true,
            illuminance: 10_000.0,
            ..default()
        },
        Transform::from_xyz(30.0, 60.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            maximum_distance: settings.max_distance,
            ..default()
        }
        .build(),
    ));
}
