use std::{error::Error, path::PathBuf};

pub enum Format {
    ARTC42,
    COMPER,
    COMPERX,
    ENIGMA,
    KOSINSKI,
    KOSPLUS,
    LZKN1,
    NEMESIS,
    ROCKET,
    SNKRLE,
    UNCOMPRESSED,
}

impl Format {
    pub fn from_extension(ext: String) -> Option<Format> {
        use Format::*;
        println!("{ext}");
        Some(match ext.as_str() {
            "eni" => ENIGMA,
            "nem" => NEMESIS,
            "bin" => UNCOMPRESSED,
            _ => todo!(),
        })
    }

    pub fn load_file(&self, filename: PathBuf) -> Result<Vec<u8>, Box<dyn Error>> {
        use Format::*;
        use mdcomp::*;
        let mut output = Vec::new();
        let result = unsafe {
            match self {
                ENIGMA => enigma_decode(filename.to_string_lossy().to_string(), &mut output),
                NEMESIS => nemesis_decode(filename.to_string_lossy().to_string(), &mut output),
                UNCOMPRESSED => {
                    output = std::fs::read(filename)?;
                    true
                }
                _ => todo!(),
            }
        };

        Ok(output)
    }
}

#[cxx::bridge]
pub mod mdcomp {
    unsafe extern "C++" {
        include!("PuyoPLN/vendor/bridge.hpp");

        unsafe fn artc42_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn artc42_decode(input: String, out: &mut Vec<u8>) -> bool;
        unsafe fn comper_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn comper_decode(input: String, out: &mut Vec<u8>) -> bool;
        unsafe fn comperx_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn comperx_decode(input: String, out: &mut Vec<u8>) -> bool;
        unsafe fn enigma_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn enigma_decode(input: String, out: &mut Vec<u8>) -> bool;
        unsafe fn kosinski_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn kosinski_decode(input: String, out: &mut Vec<u8>) -> bool;
        unsafe fn kosplus_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn kosplus_decode(input: String, out: &mut Vec<u8>) -> bool;
        unsafe fn lzkn1_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn lzkn1_decode(input: String, out: &mut Vec<u8>) -> bool;
        unsafe fn nemesis_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn nemesis_decode(input: String, out: &mut Vec<u8>) -> bool;
        unsafe fn rocket_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn rocket_decode(input: String, out: &mut Vec<u8>) -> bool;
        unsafe fn snkrle_encode(input: &mut Vec<u8>, out: String) -> bool;
        unsafe fn snkrle_decode(input: String, out: &mut Vec<u8>) -> bool;
    }
}
