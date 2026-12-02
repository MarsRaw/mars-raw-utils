use crate::{
    calibrate::{Calibration, CompleteContext, cal_fail, cal_ok, cal_warn},
    calprofile::CalProfile,
    enums::Instrument,
    marsimage::MarsImage,
    register_calibrator, util,
};

use sciimg::path;

use anyhow::Result;

#[derive(Copy, Clone)]
pub struct M20SherlocAci {}

impl Calibration for M20SherlocAci {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::M20SherlocAci)
    }

    fn process_file(
        &self,
        input_file: &str,
        cal_context: &CalProfile,
        only_new: bool,
    ) -> Result<CompleteContext> {
        let out_file = util::append_file_name(
            input_file,
            format!("-{}", cal_context.filename_suffix).as_str(),
        );
        if path::file_exists(&out_file) && only_new {
            vprintln!("Output file exists, skipping. ({})", out_file);
            return cal_warn(cal_context, &out_file);
        }

        let mut raw = MarsImage::open(input_file)?;

        vprintln!("Flatfielding...");
        raw.flatfield();

        vprintln!("Normalizing...");
        raw.image.normalize_to_16bit_with_max(255.0);

        if cal_context.auto_subframing {
            if raw.image.width == 1648 && raw.image.height == 1200 {
                vprintln!("Cropping...");
                raw.image.crop(23, 2, 1607, 1198);
            } else if raw.image.width == 1600 && raw.image.height == 1200 {
                vprintln!("Cropping...");
                raw.image.crop(23, 2, 1577, 1198);
            }
        }

        vprintln!("Writing to disk...");
        raw.update_history();
        match raw.save(&out_file) {
            Ok(_) => cal_ok(cal_context, &out_file),
            Err(why) => {
                veprintln!("Error saving file: {}", why);
                cal_fail(cal_context, &out_file)
            }
        }
    }
}

register_calibrator!("Mars2020 SHERLOC ACI", M20SherlocAci);
