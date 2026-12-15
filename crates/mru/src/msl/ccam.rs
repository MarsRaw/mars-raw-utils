use crate::{
    calibfile,
    calibrate::{Calibration, CompleteContext, cal_ok},
    calprofile::CalProfile,
    enums::{self, Instrument},
    marsimage::MarsImage,
    register_calibrator,
};

use sciimg::imagebuffer;

use anyhow::Result;

#[derive(Copy, Clone)]
pub struct MslChemCam {}

impl Calibration for MslChemCam {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::MslChemCam)
    }

    fn process_file(
        &self,
        raw_input: &MarsImage,
        cal_context: &CalProfile,
    ) -> Result<CompleteContext> {
        let mut raw = raw_input.to_owned();

        vprintln!("Loading image mask");
        let mask = imagebuffer::ImageBuffer::from_file(
            calibfile::get_calibration_file_for_instrument(
                enums::Instrument::MslChemCam,
                enums::CalFileType::Mask,
            )
            .unwrap()
            .as_str(),
        )
        .unwrap();
        raw.apply_alpha(&mask);

        let data_max = 255.0;

        if let Some(file_path) = &raw.file_path {
            if file_path.contains("EDR") {
                vprintln!("Image appears to be in standard contrast");

                vprintln!("Flatfielding...");
                raw.flatfield();
            } else if file_path.contains("EDR") {
                vprintln!("Image appears to be in enhanced contrast");
                // ... Don't do flatfielding, these appear to already been applied.
                // ... Do something about that
            }
        }

        vprintln!("Normalizing...");
        raw.image.normalize_to_16bit_with_max(data_max);

        vprintln!("Writing to disk...");
        raw.update_history();
        raw.image.set_using_alpha(true);

        cal_ok(cal_context, Some(raw))
    }
}

register_calibrator!("MSL ChemCam", MslChemCam);
