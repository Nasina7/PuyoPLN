// Prevent console window in addition to Slint window in Windows release builds when, e.g., starting the app via file manager. Ignored on other platforms.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::{cell::RefCell, error::Error, rc::Rc};

use slint::{Rgb8Pixel, SharedPixelBuffer};

slint::include_modules!();

mod project;
use project::Project;
pub mod compression;
mod mapping_puyo;
mod mapping_sonic1;

// TODO: A *LOT* of cleanup

trait Mapping {
    fn render(&mut self) -> SharedPixelBuffer<Rgb8Pixel>;
    fn set_tile(&mut self, tile: usize, x: usize, y: usize);
    fn render_tile(&mut self, tile: usize) -> SharedPixelBuffer<Rgb8Pixel>;
    fn tile_count(&mut self) -> usize;
}

fn main() -> Result<(), Box<dyn Error>> {
    let project = Rc::new(RefCell::new(Project::new()));

    let ui = AppWindow::new()?;
    let about_slint = AbtSlint::new()?;

    //let ui_handle = ui.as_weak();

    Project::init_callbacks(&ui, &project);

    let about_slint_weak = about_slint.as_weak();
    ui.on_display_about_slint(move || {
        if let Some(win) = about_slint_weak.upgrade() {
            let _ = win.show();
        }
    });

    ui.on_format_hex(move |i| format!("{i:0X}").into());

    //ui.set_plane_view(Image::from_rgb8(pixel_buffer));

    ui.run()?;

    Ok(())
}
