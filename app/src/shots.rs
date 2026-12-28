//! Pictures of the lab for whoever works on it, behind the `shots` feature: runs the lab a while,
//! looks at the whole of it, then at one strand closer and closer, and saves each view as a PPM
//! file (`cargo run --features shots -- --shots <folder>`).

use crate::lab::Lab;
use crate::zoom::Zoom;
use bevy::prelude::*;
use bevy::render::render_resource::TextureFormat;
use bevy::render::view::screenshot::{Screenshot, ScreenshotCaptured};
use std::io::Write;
use std::path::PathBuf;
use technogenesis_sim::{Current, Shape};

#[derive(Resource)]
struct Folder(PathBuf);

pub struct ShotsPlugin;

impl Plugin for ShotsPlugin {
    fn build(&self, app: &mut App) {
        let mut args = std::env::args().skip_while(|a| a != "--shots").skip(1);
        if let Some(folder) = args.next() {
            app.insert_resource(Folder(folder.into()))
                .add_systems(Update, script);
        }
    }
}

fn script(
    folder: Res<Folder>,
    mut frame: Local<u32>,
    mut lab: ResMut<Lab>,
    mut zoom: ResMut<Zoom>,
    mut commands: Commands,
    mut exit: MessageWriter<AppExit>,
) {
    *frame += 1;
    match *frame {
        20 => {
            lab.world.run_for(60.0);
            lab.speed = 2;
        }
        60 => shoot(&mut commands, &folder.0, "1-lab"),
        70 => {
            // The one where the most goes on.
            lab.selected = (lab.world.lives().iter())
                .filter(|l| l.is_alive())
                .max_by_key(|l| {
                    let links: usize = l.cell.chains.iter().map(|c| c.atoms.len()).sum();
                    links + l.cell.grains.len() + 12 * l.cell.messengers.len()
                })
                .map(|l| l.id);
            crate::zoom::toggle(&lab, &mut zoom);
            zoom.look(5.0);
        }
        190 => shoot(&mut commands, &folder.0, "2-near"),
        200 => {
            zoom.go_back();
            crate::zoom::toggle(&lab, &mut zoom);
        }
        320 => shoot(&mut commands, &folder.0, "3-strand"),
        340 => {
            zoom.go_back();
            lab.params.shape = Shape::Pools;
            lab.params.current = Current::Whirl;
            lab.apply_params();
            lab.world.run_for(20.0);
        }
        440 => shoot(&mut commands, &folder.0, "4-pools"),
        460 => {
            exit.write(AppExit::Success);
        }
        _ => {}
    }
}

fn shoot(commands: &mut Commands, folder: &std::path::Path, name: &str) {
    let path = folder.join(format!("{name}.ppm"));
    commands
        .spawn(Screenshot::primary_window())
        .observe(move |shot: On<ScreenshotCaptured>| {
            let image = &shot.image;
            let size = image.texture_descriptor.size;
            let blue_first = matches!(
                image.texture_descriptor.format,
                TextureFormat::Bgra8Unorm | TextureFormat::Bgra8UnormSrgb
            );
            let mut bytes = format!("P6\n{} {}\n255\n", size.width, size.height).into_bytes();
            for pixel in image.data.as_deref().unwrap_or_default().as_chunks::<4>().0 {
                let [r, b] = if blue_first { [2, 0] } else { [0, 2] };
                bytes.extend([pixel[r], pixel[1], pixel[b]]);
            }
            if let Err(error) = std::fs::File::create(&path).and_then(|mut f| f.write_all(&bytes)) {
                error!("{}: {error}", path.display());
            }
        });
}
