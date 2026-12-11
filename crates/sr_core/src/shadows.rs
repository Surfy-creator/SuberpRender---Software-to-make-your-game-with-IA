//! Brick 1 — lights + shadows: a sun with cascaded shadow maps.

use bevy::{light::CascadeShadowConfigBuilder, prelude::*};

/// Settings applied when the sun is spawned at startup (live tuning arrives with S2).
#[derive(Clone)]
pub struct ShadowSettings {
    /// Distance (m) up to which shadows are drawn.
    pub max_distance: f32,
    /// Sun illuminance (lux).
    pub illuminance: f32,
}

impl Default for ShadowSettings {
    fn default() -> Self {
        Self {
            max_distance: 120.0,
            illuminance: 10_000.0,
        }
    }
}

/// Spawns one shadow-casting sun at startup. Touches no global resource.
#[derive(Default)]
pub struct ShadowsBrick(pub ShadowSettings);

/// Marks the sun spawned by the brick.
#[derive(Component)]
pub struct Sun;

impl Plugin for ShadowsBrick {
    fn build(&self, app: &mut App) {
        let settings = self.0.clone();
        app.add_systems(Startup, move |commands: Commands| {
            spawn_sun(commands, &settings)
        });
    }
}

fn spawn_sun(mut commands: Commands, settings: &ShadowSettings) {
    commands.spawn((
        Sun,
        DirectionalLight {
            shadow_maps_enabled: true,
            illuminance: settings.illuminance,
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
