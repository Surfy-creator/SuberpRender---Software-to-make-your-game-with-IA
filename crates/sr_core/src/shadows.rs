//! Brick 1 — lights + shadows: a sun with cascaded shadow maps, as many cascades as the GPU type
//! affords.

use bevy::{light::CascadeShadowConfigBuilder, prelude::*, render::renderer::RenderAdapterInfo};
use wgpu_types::DeviceType;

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

/// Spawns one shadow-casting sun at startup, its cascades chosen by [`cascades_for`]. Touches no
/// global resource: a game that wants other shadows edits the [`Sun`]'s components.
#[derive(Default)]
pub struct ShadowsBrick(pub ShadowSettings);

/// Marks the sun spawned by the brick.
#[derive(Component)]
pub struct Sun;

impl Plugin for ShadowsBrick {
    fn build(&self, app: &mut App) {
        let settings = self.0.clone();
        app.add_systems(
            Startup,
            move |commands: Commands, adapter: Option<Res<RenderAdapterInfo>>| {
                spawn_sun(commands, adapter.map(|a| a.device_type), &settings)
            },
        );
    }
}

/// Shadow cascades for a GPU type, 0 meaning no shadow maps. From the S1b measurements of the
/// 10 000-cube scene (docs/04): shadows are half of an integrated GPU's render cost and 2 cascades
/// save a quarter of it; a software adapter (WARP) runs the scene at 1.4 FPS.
pub fn cascades_for(device: Option<DeviceType>) -> usize {
    match device {
        Some(DeviceType::IntegratedGpu) => 2,
        Some(DeviceType::Cpu) => 0,
        // Discrete, virtual or unknown GPU, or no renderer (headless): Bevy's default.
        _ => 4,
    }
}

fn spawn_sun(mut commands: Commands, device: Option<DeviceType>, settings: &ShadowSettings) {
    let cascades = cascades_for(device);
    info!("shadows: {cascades} cascades for adapter type {device:?}");
    commands.spawn((
        Sun,
        DirectionalLight {
            shadow_maps_enabled: cascades > 0,
            illuminance: settings.illuminance,
            ..default()
        },
        Transform::from_xyz(30.0, 60.0, 20.0).looking_at(Vec3::ZERO, Vec3::Y),
        CascadeShadowConfigBuilder {
            num_cascades: cascades.max(1),
            maximum_distance: settings.max_distance,
            ..default()
        }
        .build(),
    ));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fewer_shadows_on_weaker_gpus() {
        assert_eq!(cascades_for(Some(DeviceType::DiscreteGpu)), 4);
        assert_eq!(cascades_for(Some(DeviceType::IntegratedGpu)), 2);
        assert_eq!(cascades_for(Some(DeviceType::Cpu)), 0);
        assert_eq!(cascades_for(None), 4);
    }
}
