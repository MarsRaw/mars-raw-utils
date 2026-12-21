use crate::{calibfile, enums, marsimage::MarsImage, memcache::load_image};

use anyhow::Result;

pub fn load_flat(instrument: enums::Instrument) -> Result<MarsImage> {
    match calibfile::get_calibration_file_for_instrument(instrument, enums::CalFileType::FlatField)
    {
        Ok(cal_file) => {
            // TODO: Get rid of all the -scalefactor- stuff in the calibration files
            let adjusted_file = cal_file.replace("-scalefactor-", "sf1");
            info!("Loading calibration file from {}", adjusted_file);
            Ok(MarsImage::from_image(
                &load_image(adjusted_file).unwrap(),
                instrument,
            ))
        }
        Err(e) => Err(e),
    }
}
