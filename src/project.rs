use ini::Ini;
use rfd::FileDialog;
use slint::{
    ComponentHandle, Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, SharedString, VecModel,
};
use std::{cell::RefCell, error::Error, path::PathBuf, rc::Rc};

use crate::{AppWindow, Mapping, mapping_puyo::MappingPuyo, mapping_sonic1::MappingS1};

pub struct Project {
    loaded: bool,
    version: String,

    mappings: Vec<(String, Box<dyn Mapping>)>,
    selected: isize,

    // Slint Stuff
    maps: ModelRc<SharedString>,
}

impl Project {
    pub fn new() -> Project {
        Project {
            loaded: false,
            version: "".to_string(),
            mappings: Vec::new(),
            selected: -1,

            maps: ModelRc::new(VecModel::from(Vec::new())),
        }
    }

    fn load(ui: AppWindow, s: &Rc<RefCell<Self>>, filename: String) -> Result<(), Box<dyn Error>> {
        let mut project = s.borrow_mut();
        let ini = Ini::load_from_file(filename.clone())?;
        // TODO: Check this unwrap for potential issues.
        let base = PathBuf::from(filename)
            .parent()
            .unwrap()
            .to_string_lossy()
            .to_string()
            + "/";

        for (sec, prop) in ini.iter() {
            println!("Section: {:?} {:?}", sec, prop);
            if let Some(section_name) = sec {
                project.maps.push_row(section_name.into());

                // TODO: Change base.clone() to something better.
                let map_width = prop
                    .get("width")
                    .ok_or("Mapping entry does not contain 'width' field.")?
                    .parse()?;
                let map_height = prop
                    .get("height")
                    .ok_or("Mapping entry does not contain 'height' field.")?
                    .parse()?;
                let map: Box<dyn Mapping> = match project.version.as_str() {
                    "S1" => Box::new(MappingS1::new(map_width, map_height, &base, prop)?),
                    "Puyo" => Box::new(MappingPuyo::new(map_width, map_height, &base, prop)?),
                    _ => unreachable!(),
                };
                project.mappings.push((section_name.to_string(), map));
            } else {
                if let Some(version) = prop.get("version") {
                    project.version = version.to_string();
                } else {
                    return Err("Project INI contains no 'version' field.".into());
                }
            }
        }

        project.loaded = true;
        ui.set_maps(project.maps.clone());

        Ok(())
    }

    pub fn init_callbacks(ui: &AppWindow, s: &Rc<RefCell<Self>>) {
        ui.on_open_project_dialog(move || {
            let files = FileDialog::new()
                .add_filter("project", &["ini"])
                .set_directory("/")
                .pick_file();

            if let Some(f) = files {
                SharedString::from(f.to_string_lossy().to_string())
            } else {
                SharedString::new()
            }
        });

        let u = ui.as_weak();
        let p = s.clone();
        ui.on_load_project(move |filename| {
            match Project::load(u.upgrade().unwrap(), &p, filename.to_string()) {
                Ok(_) => true,
                Err(e) => {
                    println!("Err: {e:?}");
                    false
                }
            }
        });

        let u = ui.as_weak();
        let p = s.clone();
        ui.on_place_tile(move |t, x, y| {
            let mut project = p.borrow_mut();
            let map = project.selected as usize;
            let m = &mut project.mappings[map];
            m.1.set_tile(t as usize, x as usize, y as usize);
            u.upgrade()
                .unwrap()
                .set_plane_view(Image::from_rgb8(m.1.render()))
        });

        let p = s.clone();
        ui.on_get_folders(move |maps| {
            let mut project = p.borrow_mut();
            let folders = VecModel::from(Vec::new());

            for m in maps.iter() {
                if let Some(name) = m.split_once("\\\\")
                    && !folders.iter().any(|n| n == &name.0)
                {
                    folders.push(name.0.into());
                }
            }

            ModelRc::new(folders)
        });

        let p = s.clone();
        ui.on_get_maps_in_folder(move |maps, folder| {
            println!("Called for {folder}");
            let mut project = p.borrow_mut();
            let mut outmaps: VecModel<SharedString> = VecModel::from(Vec::new());

            for map in maps.iter() {
                if folder != "" {
                    if let Some(name) = map.split_once("\\\\")
                        && folder == name.0
                    {
                        outmaps.push(name.1.into());
                        println!("Added {}", name.1);
                    }
                } else {
                    if let None = map.split_once("\\\\") {
                        println!("Added {map}");
                        outmaps.push(map);
                    }
                }
            }

            ModelRc::new(outmaps)
        });

        let u: slint::Weak<AppWindow> = ui.as_weak();
        let p = s.clone();
        ui.on_open_mapping(move |map| {
            let mut project = p.borrow_mut();

            for (i, (name, _)) in project.mappings.iter().enumerate() {
                if map == name {
                    project.selected = i as isize;
                    break;
                }
            }

            let ind = project.selected as usize;
            let map = &mut project.mappings[ind].1;
            u.upgrade()
                .unwrap()
                .set_plane_view(Image::from_rgb8(map.render()));

            let mut tiles = Vec::new();
            for t in 0..map.tile_count() {
                tiles.push(Image::from_rgb8(map.render_tile(t)));
            }

            u.upgrade()
                .unwrap()
                .set_tiles(ModelRc::new(VecModel::from(tiles)))

            //u.upgrade().unwrap().set_mapping_list();
        });
    }
}

