//! Brick 0 — socle: window, render plugins and frame-time diagnostics.

use bevy::{diagnostic::FrameTimeDiagnosticsPlugin, prelude::*, window::PresentMode};

/// Window and diagnostics every SuperbRender app starts with.
pub struct SocleBrick {
    pub title: String,
    /// `false` turns vsync off, for performance measurements.
    pub vsync: bool,
}

impl Default for SocleBrick {
    fn default() -> Self {
        Self {
            title: "SuperbRender".into(),
            vsync: true,
        }
    }
}

impl Plugin for SocleBrick {
    fn build(&self, app: &mut App) {
        let present_mode = if self.vsync {
            PresentMode::AutoVsync
        } else {
            PresentMode::AutoNoVsync
        };
        app.add_plugins((
            DefaultPlugins.set(WindowPlugin {
                primary_window: Some(Window {
                    title: self.title.clone(),
                    present_mode,
                    ..default()
                }),
                ..default()
            }),
            FrameTimeDiagnosticsPlugin::default(),
        ));
    }
}
