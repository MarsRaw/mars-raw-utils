use crate::{
    calibrate::{Calibration, CompleteContext, cal_ok},
    calprofile::CalProfile,
    enums::{self, Instrument},
    flatfield,
    marsimage::MarsImage,
    register_calibrator,
};

use anyhow::Result;

#[derive(Copy, Clone)]
pub struct M20SkyCam {}

impl Calibration for M20SkyCam {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::M20SkyCam)
    }

    fn process_file(
        &self,
        raw_input: &MarsImage,
        cal_context: &CalProfile,
    ) -> Result<CompleteContext> {
        let mut raw = raw_input.to_owned();

        vprintln!("Flatfielding...");
        let flat = flatfield::load_flat(enums::Instrument::M20SkyCam).unwrap();
        raw.flatfield_with_flat(&flat);

        if cal_context.hot_pixel_detection_threshold > 0.0 {
            vprintln!(
                "Hot pixel correction with variance threshold {}...",
                cal_context.hot_pixel_detection_threshold
            );
            raw.hot_pixel_correction(
                cal_context.hot_pixel_window_size,
                cal_context.hot_pixel_detection_threshold,
            );
        }

        vprintln!("Normalizing...");
        raw.image.normalize_to_16bit_with_max(255.0);

        // Trim off border pixels
        vprintln!("Cropping border pixels...");
        let crop_to_width = raw.image.width - 34;
        let crop_to_height = raw.image.height - 2;
        raw.image.crop(18, 1, crop_to_width, crop_to_height);

        vprintln!("Writing to disk...");
        raw.update_history();

        cal_ok(cal_context, Some(raw))
    }
}

register_calibrator!("Mars2020 SkyCam", M20SkyCam);
