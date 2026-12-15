use crate::{
    calibrate::{Calibration, CompleteContext, cal_ok},
    calprofile::CalProfile,
    decompanding,
    enums::{self, Instrument},
    marsimage::MarsImage,
    register_calibrator,
};

use anyhow::Result;

#[derive(Copy, Clone)]
pub struct M20EdlRdcam {}

impl Calibration for M20EdlRdcam {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::M20EdlRdcam)
    }

    fn process_file(
        &self,
        raw_input: &MarsImage,
        cal_context: &CalProfile,
    ) -> Result<CompleteContext> {
        let mut raw = raw_input.to_owned();

        let data_max = if cal_context.apply_ilt {
            vprintln!("Decompanding...");
            let lut = decompanding::get_ilt_for_instrument(enums::Instrument::M20EdlRdcam).unwrap();
            raw.decompand(&lut);
            lut.max() as f32
        } else {
            255.0
        };

        if raw.image.is_grayscale() {
            vprintln!("Debayering...");
            raw.debayer_with_method(cal_context.debayer_method);
        }

        vprintln!("Applying color weights...");
        raw.apply_weight(
            cal_context.red_scalar,
            cal_context.green_scalar,
            cal_context.blue_scalar,
        );

        vprintln!("Normalizing...");
        raw.image.normalize_to_16bit_with_max(data_max);

        vprintln!("Writing to disk...");
        raw.update_history();

        cal_ok(cal_context, Some(raw))
    }
}

register_calibrator!("Mars2020 EDL Cameras", M20EdlRdcam);
