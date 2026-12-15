use crate::{
    calibfile,
    calibrate::{Calibration, CompleteContext, cal_ok},
    calprofile::CalProfile,
    decompanding,
    enums::{self, Instrument},
    flatfield,
    marsimage::MarsImage,
    memcache::load_image,
    register_calibrator,
};

use anyhow::Result;

#[derive(Copy, Clone)]
pub struct M20SuperCam {}

impl Calibration for M20SuperCam {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::M20SuperCam)
    }

    fn process_file(
        &self,
        raw_input: &MarsImage,
        cal_context: &CalProfile,
    ) -> Result<CompleteContext> {
        let mut raw = raw_input.to_owned();

        vprintln!("Destretching...");
        raw.destretch_image();

        vprintln!("Loading image mask");
        let mask_file_path = calibfile::get_calibration_file_for_instrument(
            enums::Instrument::M20SuperCam,
            enums::CalFileType::Mask,
        )
        .unwrap();
        vprintln!("Loading supercam mask from {}", mask_file_path);
        let mask = load_image(mask_file_path)?;
        raw.apply_alpha(mask.get_band(0));
        raw.image.set_using_alpha(true);

        let data_max = if cal_context.apply_ilt {
            vprintln!("Decompanding...");
            let lut = decompanding::get_ilt_for_instrument(enums::Instrument::M20SuperCam)
                .expect("Failed to determine ILT for M20 SuperCam");
            raw.decompand(&lut);
            lut.max() as f32
        } else {
            255.0
        };

        if raw.file_path.clone().unwrap_or_default().contains("ECM") && raw.image.is_grayscale() {
            vprintln!("Image appears to be grayscale, applying debayering...");
            raw.debayer_with_method(cal_context.debayer_method);
        }

        // Gonna start with standard rectangular flat field, but should really
        // mask it to just the round light-collecting area of the image.
        vprintln!("Flatfielding...");
        let flat = flatfield::load_flat(enums::Instrument::M20SuperCam)
            .expect("Failed to load flatfield image for M20 SuperCam");
        raw.flatfield_with_flat(&flat);

        vprintln!("Applying color weights...");
        raw.apply_weight(
            cal_context.red_scalar,
            cal_context.green_scalar,
            cal_context.blue_scalar,
        );

        if cal_context.auto_subframing {
            raw.crop(1, 1, raw.image.width - 2, raw.image.height - 2);
        }

        if cal_context.decorrelate_color {
            vprintln!("Normalizing with decorrelated colors...");
            raw.image.normalize_to_16bit_decorrelated();
        } else {
            vprintln!("Normalizing with correlated colors...");
            raw.image.normalize_to_16bit_with_max(data_max);
        }

        vprintln!("Writing to disk...");
        raw.update_history();

        cal_ok(cal_context, Some(raw))
    }
}

register_calibrator!("Mars2020 SuperCam", M20SuperCam);
