use crate::{
    calibrate::{Calibration, CompleteContext, cal_ok},
    calprofile::CalProfile,
    decompanding,
    enums::{self, Instrument},
    inpaintmask,
    marsimage::MarsImage,
    register_calibrator,
};

use anyhow::Result;

#[derive(Copy, Clone)]
pub struct PsycheCameraA {}
impl Calibration for PsycheCameraA {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::PsycheCameraA)
    }

    fn process_file(
        &self,
        raw_input: &MarsImage,
        cal_context: &CalProfile,
    ) -> Result<CompleteContext> {
        let mut raw = raw_input.to_owned();

        let data_max = if cal_context.apply_ilt {
            info!("Decompanding...");
            let lut =
                decompanding::get_ilt_for_instrument(enums::Instrument::PsycheCameraA).unwrap();
            raw.decompand(&lut);
            lut.max() as f32
        } else {
            255.0
        };

        if raw.image.width == 1648 {
            info!("Applying Dark Signal Correction. Reference column is 15");
            raw.dark_signal_correction_with_ref_cols(15);
        } else {
            info!(
                "Reference columns may have been cropped due to subframing. Skipping dark signal correction."
            );
        }

        if (cal_context.desmear_epsilon - 0.0).abs() > f32::EPSILON {
            info!(
                "Applying CCD frame-transfer smear correction with epsilon of {}",
                cal_context.desmear_epsilon
            );
            raw.desmear_ccd_image(cal_context.desmear_epsilon);
        } // else, don't bother

        info!("Applying inpainting repair of blemishes...");
        let inpaint_mask = inpaintmask::load_mask(enums::Instrument::PsycheCameraA).unwrap();
        raw.apply_inpaint_fix_with_mask(&inpaint_mask)?;

        if raw.image.width == 1648 && raw.image.height == 1200 {
            vprintln!("Cropping out dark reference pixels...");
            raw.image.crop(48, 16, 1584, 1184);
        }

        info!("Normalizing for 16bit output");
        raw.image.normalize_to_16bit_with_max(data_max);

        info!("Writing to disk...");
        raw.update_history();

        cal_ok(cal_context, Some(raw))
    }
}

register_calibrator!("Psyche Camera A", PsycheCameraA);
