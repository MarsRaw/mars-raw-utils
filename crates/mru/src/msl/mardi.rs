use crate::{
    calibrate::{Calibration, CompleteContext, cal_ok},
    calprofile::CalProfile,
    decompanding,
    enums::Instrument,
    marsimage::MarsImage,
    register_calibrator,
};

use anyhow::{Result, anyhow};

#[derive(Copy, Clone)]
pub struct MslMardi {}

impl Calibration for MslMardi {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::MslMARDI)
    }

    fn process_file(
        &self,
        raw_input: &MarsImage,
        cal_context: &CalProfile,
    ) -> Result<CompleteContext> {
        let mut raw = raw_input.to_owned();

        let instrument = match raw.metadata.instrument() {
            Ok(instrument) => instrument,
            Err(why) => {
                return Err(anyhow!(
                    "Unable to determine camera instrument from metadata: {:?}",
                    why
                ));
            }
        };

        let data_max = if cal_context.apply_ilt {
            vprintln!("Decompanding...");
            let lut = decompanding::get_ilt_for_instrument(instrument).unwrap();
            raw.decompand(&lut);
            lut.max() as f32
        } else {
            255.0
        };

        vprintln!("Flatfielding...");
        raw.flatfield();

        vprintln!("Applying color weights...");
        raw.apply_weight(
            cal_context.red_scalar,
            cal_context.green_scalar,
            cal_context.blue_scalar,
        );

        vprintln!("Cropping...");
        raw.image.crop(24, 6, 1599, 1188);

        vprintln!("Normalizing...");
        raw.image.normalize_to_16bit_with_max(data_max);

        vprintln!("Writing to disk...");
        raw.update_history();

        cal_ok(cal_context, Some(raw))
    }
}

register_calibrator!("MSL Mars Descent Imager", MslMardi);
