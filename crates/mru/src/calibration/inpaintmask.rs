// https://www.researchgate.net/publication/238183352_An_Image_Inpainting_Technique_Based_on_the_Fast_Marching_Method

use std::path::Path;

use crate::{calibration::calibfile, constants, enums, memcache};

use sciimg::{imagebuffer::ImageBuffer, path};

use anyhow::Result;
use anyhow::anyhow;

fn determine_mask_file(instrument: enums::Instrument) -> Result<String> {
    calibfile::get_calibration_file_for_instrument(instrument, enums::CalFileType::InpaintMask)
}

pub fn inpaint_supported_for_instrument(instrument: enums::Instrument) -> bool {
    let r = determine_mask_file(instrument);
    r.is_ok()
}

fn load_mask_file<P: AsRef<Path>>(
    filename: P,
    instrument: enums::Instrument,
) -> Result<ImageBuffer> {
    vprintln!("Loading inpaint mask file {:?}", filename.as_ref());

    if !path::file_exists(&filename) {
        return Err(anyhow!(constants::status::FILE_NOT_FOUND));
    }

    let mask = memcache::load_imagebuffer(filename)?;

    match instrument {
        enums::Instrument::MslMAHLI => mask.get_subframe(32, 16, 1584, 1184),
        _ => Ok(mask),
    }
}

pub fn load_mask(instrument: enums::Instrument) -> Result<ImageBuffer> {
    let mask_file = determine_mask_file(instrument)?;

    load_mask_file(mask_file.as_str(), instrument)
}
