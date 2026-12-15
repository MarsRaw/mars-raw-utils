use crate::{
    calibrate::{Calibration, CompleteContext, cal_ok},
    calprofile::CalProfile,
    enums::Instrument,
    marsimage::MarsImage,
    register_calibrator,
};

use anyhow::Result;

#[derive(Copy, Clone)]
pub struct M20Pixl {}

impl Calibration for M20Pixl {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::M20Pixl)
    }

    fn process_file(
        &self,
        raw_input: &MarsImage,
        cal_context: &CalProfile,
    ) -> Result<CompleteContext> {
        let mut raw = raw_input.to_owned();

        vprintln!("Flatfielding...");
        raw.flatfield();

        vprintln!("Normalizing...");
        raw.image.normalize_to_16bit_with_max(255.0);

        vprintln!("Writing to disk...");
        raw.update_history();

        cal_ok(cal_context, Some(raw))
    }
}

register_calibrator!("Mars2020 PIXL", M20Pixl);
