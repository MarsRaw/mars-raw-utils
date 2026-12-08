use crate::{
    calibrate::{Calibration, CompleteContext, cal_fail, cal_ok, cal_warn},
    calprofile::CalProfile,
    decompanding,
    enums::{self, Instrument},
    flatfield, inpaintmask,
    marsimage::MarsImage,
    register_calibrator, util,
};

use sciimg::prelude::*;

use anyhow::{Result, anyhow};

#[derive(Copy, Clone)]
pub struct MslMastcam {}

impl Calibration for MslMastcam {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(
            instrument,
            Instrument::MslMastcamLeft | Instrument::MslMastcamRight
        )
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

        let mut raw = MarsImage::open_dct_coefficient_fix(input_file)?;

        let instrument = match raw.metadata.instrument() {
            Ok(instrument) => instrument,
            Err(why) => {
                return Err(anyhow!(
                    "Unable to determine camera instrument from metadata: {:?}",
                    why
                ));
            }
        };

        let lut = decompanding::get_ilt_for_instrument(instrument).unwrap();
        let data_max = if cal_context.apply_ilt {
            vprintln!("Decompanding...");
            raw.decompand(&lut);
            lut.max() as f32
        } else {
            255.0
        };

        if
        /*util::filename_char_at_pos(&input_file, 22) == 'E' &&*/
        raw.image.is_grayscale() {
            vprintln!("Image appears to be grayscale, applying debayering...");
            raw.debayer_with_method(cal_context.debayer_method);
        }

        let mut inpaint_mask = inpaintmask::load_mask(instrument).unwrap();
        let mut flat = flatfield::load_flat(instrument).unwrap();

        // Cropping out the dark pixels

        if raw.image.width == 1536 {
            raw.image.crop(161, 0, 1328, raw.image.height);
        }

        if raw.image.width == 1600 && raw.image.height == 1200 {
            raw.image.crop(125, 13, 1328, 1184);
        }

        vprintln!("Flatfielding...");

        if instrument == enums::Instrument::MslMastcamRight {
            if raw.image.width == 1328 && raw.image.height == 1184 {
                //x160, y16
                flat.image.crop(160, 16, 1328, 1184);
                inpaint_mask = inpaint_mask.get_subframe(160, 16, 1328, 1184).unwrap();
            } else if raw.image.width == 848 && raw.image.height == 848 {
                //x400, y192
                flat.image.crop(400, 192, 848, 848);
                inpaint_mask = inpaint_mask.get_subframe(400, 192, 848, 848).unwrap();
            } else if raw.image.width == 1344 && raw.image.height == 1200 {
                //x400, y192
                flat.image.crop(160, 0, 1344, 1200);
                inpaint_mask = inpaint_mask.get_subframe(160, 0, 1344, 1200).unwrap();
            }
            if raw.image.get_mode() == ImageMode::U8BIT {
                flat.image
                    .normalize_to_12bit_with_max(lut.max() as f32, 255.0);
                flat.compand(&lut);
            }
        }

        if instrument == enums::Instrument::MslMastcamLeft {
            if raw.image.width == 1328 && raw.image.height == 1184 {
                //9
                flat.image.crop(160, 16, 1328, 1184);
                inpaint_mask = inpaint_mask.get_subframe(160, 16, 1328, 1184).unwrap();
            } else if raw.image.width == 1152 && raw.image.height == 432 {
                flat.image.crop(305, 385, 1152, 432);
                inpaint_mask = inpaint_mask.get_subframe(305, 385, 1152, 432).unwrap();
            } else if raw.image.width == 1600 && raw.image.height == 1200 {
                flat.image.crop(33, 0, 1600, 1200);
                inpaint_mask = inpaint_mask.get_subframe(33, 0, 1600, 1200).unwrap();
            } else if raw.image.width == 1456 && raw.image.height == 640 {
                flat.image.crop(96, 280, 1456, 640);
                inpaint_mask = inpaint_mask.get_subframe(96, 280, 1456, 640).unwrap();
            } else if raw.image.width == 672 && raw.image.height == 896 {
                flat.image.crop(112, 48, 672, 896);
                inpaint_mask = inpaint_mask.get_subframe(112, 48, 672, 896).unwrap();
            } else if raw.image.width == 752 && raw.image.height == 432 {
                flat.image.crop(96, 384, 752, 432);
                inpaint_mask = inpaint_mask.get_subframe(96, 384, 752, 432).unwrap();
            }

            if raw.image.get_mode() == ImageMode::U8BIT {
                flat.image
                    .normalize_to_12bit_with_max(lut.max() as f32, 255.0);
                flat.compand(&lut);
            }
        }

        vprintln!(
            "Raw: {}/{}, Flat: {}/{}",
            raw.image.width,
            raw.image.height,
            flat.image.width,
            flat.image.height
        );

        // Catch some subframing edge cases
        if flat.image.width > raw.image.width {
            let x = (flat.image.width - raw.image.width) / 2;
            let y = (flat.image.height - raw.image.height) / 2;
            vprintln!(
                "Cropping flat/inpaint mask with x/y/width/height: {},{} {}x{}",
                x,
                y,
                raw.image.width,
                raw.image.height
            );
            flat.image.crop(x, y, raw.image.width, raw.image.height);
            inpaint_mask = inpaint_mask
                .get_subframe(x, y, raw.image.width, raw.image.height)
                .unwrap();
        }

        flat.apply_inpaint_fix_with_mask(&inpaint_mask)?;

        vprintln!(
            "Raw: {}/{}, Flat: {}/{}",
            raw.image.width,
            raw.image.height,
            flat.image.width,
            flat.image.height
        );

        raw.flatfield_with_flat(&flat);

        // Only inpaint with the same size as the mask until we can reliably determine
        // subframing sensor location.
        //if raw.image.width == 1328 && raw.image.height == 1184 {
        vprintln!("Inpainting...");
        raw.apply_inpaint_fix_with_mask(&inpaint_mask)?;
        //}

        vprintln!("Applying color weights...");
        raw.apply_weight(
            cal_context.red_scalar,
            cal_context.green_scalar,
            cal_context.blue_scalar,
        );

        if cal_context.color_noise_reduction && cal_context.color_noise_reduction_amount > 0 {
            vprintln!("Color noise reduction...");
            raw.image
                .reduce_color_noise(cal_context.color_noise_reduction_amount);
        }

        vprintln!("Cropping...");
        if cal_context.auto_subframing {
            raw.image
                .crop(3, 3, raw.image.width - 6, raw.image.height - 6);
        }

        if cal_context.srgb_color_correction {
            vprintln!("Applying sRGB color conversion");
            raw.image
                .convert_colorspace(color::ColorSpaceType::RGB, color::ColorSpaceType::sRGB)?;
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
        match raw.save(&out_file) {
            Ok(_) => cal_ok(cal_context, &out_file),
            Err(why) => {
                veprintln!("Error saving file: {}", why);
                cal_fail(cal_context, &out_file)
            }
        }
    }
}

register_calibrator!("MSL MastCam", MslMastcam);
