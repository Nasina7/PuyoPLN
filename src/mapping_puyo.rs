use std::error::Error;

use ini::Properties;
use slint::{Image, Model, ModelRc, Rgb8Pixel, SharedPixelBuffer, SharedString, VecModel};

use crate::Mapping;

pub struct MappingPuyo {
    frame: SharedPixelBuffer<Rgb8Pixel>,

    map: Vec<u8>,
    map_width: usize,
    map_height: usize,
    art: Vec<u8>,
    pal: Vec<u8>,
    format: MappingPuyoFormat,
}

impl MappingPuyo {
    #[rustfmt::skip]
    pub fn new(map_width: usize, map_height: usize, base: &String, prop: &Properties) -> Result<MappingPuyo, Box<dyn Error>> {
        Ok(MappingPuyo {
            frame: SharedPixelBuffer::<Rgb8Pixel>::new(map_width as u32 * 8, map_height as u32 * 8),
            map_width,
            map_height,
            map: std::fs::read(base.clone() + prop.get("mappings").ok_or("Mapping entry does not contain 'map' field.")?)?,
            art: std::fs::read(base.clone() + prop.get("tiles").ok_or("Mapping entry does not contain 'tiles' field.")?)?,
            pal: std::fs::read(base.clone() + prop.get("palette").ok_or("Mapping entry does not contain 'palette' field.")?)?,
            format: match prop.get("format").ok_or("Mapping entry does not contain 'format' field.")? {
                "Byte" => MappingPuyoFormat::Byte,
                "Word" => MappingPuyoFormat::Word,
                "Pal" => MappingPuyoFormat::Pal,
                _ => return Err("Mapping 'format' field is set to an invalid value.".into()),
            }
        })
    }
}

enum MappingPuyoFormat {
    Byte,
    Word,
    Pal,
}

impl Mapping for MappingPuyo {
    fn render(&mut self) -> SharedPixelBuffer<Rgb8Pixel> {
        let frame = self.frame.make_mut_bytes();
        let width = self.map_width * 8;
        let height = self.map_height * 8;

        for yt in 0..self.map_height {
            for xt in 0..self.map_width {
                let index = ((yt * self.map_width) + xt) * 2;
                let entry = (self.map[index] as u16) << 8 | self.map[index + 1] as u16;
                let tile = entry as usize * 0x20;
                for y in 0..8 {
                    for x in 0..8 {
                        let byte = self.art[tile + (y * 4) + (x / 2)];
                        let color = (byte as usize >> 4 * ((x & 1) ^ 1)) & 0xF;
                        let c =
                            (self.pal[color * 2] as u16) << 8 | self.pal[(color * 2) + 1] as u16;

                        frame[((yt * 8 + y) * width + (xt * 8 + x)) * 3] = (((c) & 0xF) << 4) as u8;
                        frame[((yt * 8 + y) * width + (xt * 8 + x)) * 3 + 1] =
                            (((c >> 4) & 0xF) << 4) as u8;
                        frame[((yt * 8 + y) * width + (xt * 8 + x)) * 3 + 2] =
                            (((c >> 8) & 0xF) << 4) as u8;
                    }
                }
            }
        }

        self.frame.clone()
    }

    fn render_tile(&mut self, tile: usize) -> SharedPixelBuffer<Rgb8Pixel> {
        let mut frame = SharedPixelBuffer::<Rgb8Pixel>::new(8, 8);
        let f = frame.make_mut_bytes();

        let tile = tile as usize * 0x20;
        for y in 0..8 {
            for x in 0..8 {
                let byte = self.art[tile + (y * 4) + (x / 2)];
                let color = (byte as usize >> 4 * ((x & 1) ^ 1)) & 0xF;
                let c = (self.pal[color * 2] as u16) << 8 | self.pal[(color * 2) + 1] as u16;

                f[(y * 8 + x) * 3] = (((c) & 0xF) << 4) as u8;
                f[(y * 8 + x) * 3 + 1] = (((c >> 4) & 0xF) << 4) as u8;
                f[(y * 8 + x) * 3 + 2] = (((c >> 8) & 0xF) << 4) as u8;
            }
        }

        frame
    }

    fn tile_count(&mut self) -> usize {
        self.art.len() / 0x20
    }

    fn set_tile(&mut self, tile: usize, x: usize, y: usize) {
        if x < self.map_width && y < self.map_height {
            self.map[((y * self.map_width) + (x)) * 2 + 1] = tile as u8;
        }
    }
}

