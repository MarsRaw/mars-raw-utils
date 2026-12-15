use crate::{
    calibrate::{Calibration, CompleteContext, cal_ok},
    calprofile::CalProfile,
    enums::Instrument,
    marsimage::MarsImage,
    register_calibrator,
};

use anyhow::Result;

#[derive(Copy, Clone)]
pub struct M20SherlocAci {}

impl Calibration for M20SherlocAci {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::M20SherlocAci)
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

        cal_ok(cal_context, Some(raw))
    }
}

register_calibrator!("Mars2020 SHERLOC ACI", M20SherlocAci);
