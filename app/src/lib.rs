//! Technogenesis: a lab, somewhere between a tool and a game, where life forms with a DNA of their own drift
//! in a square of water. Nobody steers them: one only changes the lab's settings and how fast time
//! goes, and watches them touch, fuse into children, and wear and mutate under random rays.
//!
//! The simulation is `technogenesis-sim`; this crate shows it (meshes built every frame, gizmos, bloom) and
//! holds the panels.

// Bevy systems take queries whose types clippy finds complex; that is how Bevy is written.
#![allow(clippy::type_complexity)]

mod lab;
pub mod lang;
#[cfg(not(target_arch = "wasm32"))]
mod pace;
#[cfg(feature = "shots")]
mod shots;
mod ui;
mod view;
#[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
mod window_icon;
mod zoom;

use bevy::camera::{Hdr, ScalingMode};
use bevy::core_pipeline::tonemapping::Tonemapping;
use bevy::post_process::bloom::Bloom;
use bevy::prelude::*;
use bevy::window::WindowResolution;

/// The water the lab floats in, outside the square.
const OUTSIDE: Color = Color::srgb(0.008, 0.016, 0.024);

pub fn run() {
    let mut app = App::new();
    #[cfg(not(any(target_arch = "wasm32", target_os = "android")))]
    app.add_plugins(window_icon::WindowIconPlugin);
    app.insert_resource(ClearColor(OUTSIDE))
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Technogenesis".into(),
                resolution: WindowResolution::new(1280, 760),
                canvas: Some("#lab".into()),
                fit_canvas_to_parent: true,
                prevent_default_event_handling: true,
                ..default()
            }),
            ..default()
        }))
        .add_plugins((
            lab::LabPlugin,
            zoom::ZoomPlugin,
            view::ViewPlugin,
            ui::UiPlugin,
        ))
        .add_systems(Startup, setup_camera)
        .add_systems(First, cap_density);
    #[cfg(not(target_arch = "wasm32"))]
    app.add_plugins(pace::PacePlugin);
    #[cfg(feature = "shots")]
    app.add_plugins(shots::ShotsPlugin);
    app.run();
}

fn setup_camera(mut commands: Commands, lab: Res<lab::Lab>) {
    let side = zoom::Zoom::whole(lab.world.params().arena);
    commands.spawn((
        Camera2d,
        Hdr,
        Tonemapping::None,
        Bloom {
            intensity: 0.18,
            ..Bloom::NATURAL
        },
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::AutoMin {
                min_width: side,
                min_height: side,
            },
            ..OrthographicProjection::default_2d()
        }),
    ));
}

/// On the web, at most 2 pixels per CSS pixel: beyond that a phone heats for lines nobody can
/// tell apart.
fn cap_density(mut windows: Query<&mut Window>) {
    if !cfg!(target_arch = "wasm32") {
        return;
    }
    for mut window in &mut windows {
        let wanted = window.resolution.base_scale_factor().clamp(1.0, 2.0);
        if window.resolution.scale_factor_override() != Some(wanted) {
            window.resolution.set_scale_factor_override(Some(wanted));
        }
    }
}
