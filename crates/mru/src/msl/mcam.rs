use crate::{
    calibrate::{Calibration, CompleteContext, cal_fail, cal_ok, cal_warn},
    calprofile::CalProfile,
    decompanding,
    enums::Instrument,
    flatfield, inpaintmask,
    marsimage::MarsImage,
    metadata::Subframe,
    register_calibrator, util,
};

use sciimg::prelude::*;

use anyhow::{Result, anyhow};

// first sample, first line, width, height, downsample
// TODO: Convert this to a struct in Metadata
type SubframeTuple = (usize, usize, usize, usize, usize);

struct SubframeDownsample {
    subframe: Subframe,
    scale_factor: usize,
}

impl SubframeDownsample {
    pub fn from_tuple(t: SubframeTuple) -> Self {
        SubframeDownsample {
            subframe: Subframe {
                start_sample: t.0,
                start_line: t.1,
                width: t.2,
                height: t.3,
            },
            scale_factor: t.4,
        }
    }
}

fn center_sensor_subframe(width: usize, height: usize) -> SubframeTuple {
    let start_sample = 1648 / 2 - width / 2;
    let start_line = 1200 / 2 - height / 2;
    (start_sample, start_line, width, height, 1)
}

fn get_expected_subframing_mast_left(width: usize, height: usize) -> SubframeTuple {
    match (width, height) {
        (1648, 1200) => (1, 1, 1648, 1200, 1),
        (1600, 1200) => (33, 1, 1600, 1200, 1),
        (1328, 1184) => (161, 17, 1328, 1184, 1),
        (1152, 1536) => (17, 17, 1152, 1536, 1),
        (1152, 432) => (305, 385, 1152, 432, 1),
        (752, 432) => (97, 385, 752, 432, 1),
        (672, 896) => (113, 49, 672, 896, 1),
        (512, 512) => (545, 321, 512, 512, 1),
        (384, 320) => (625, 721, 384, 320, 1),
        (128, 1200) => (577, 1, 128, 1200, 1),
        (128, 128) => (641, 545, 128, 128, 1),
        (80, 112) => (113, 49, 80, 112, 8),
        _ => center_sensor_subframe(width, height),
    }
}

fn get_expected_subframing_mast_right(width: usize, height: usize) -> SubframeTuple {
    match (width, height) {
        (1648, 1200) => (1, 1, 1648, 1200, 1),
        (1600, 1200) => (33, 1, 1600, 1200, 1),
        (1536, 1152) => (17, 17, 1536, 1152, 1),
        (1328, 1184) => (161, 17, 1328, 1184, 1),
        (1152, 944) => (305, 33, 1152, 944, 1),
        (848, 848) => (401, 193, 848, 848, 1),
        (128, 128) => (769, 545, 128, 128, 1),
        _ => center_sensor_subframe(width, height),
    }
}

fn get_expected_subframing(
    instrument: Instrument,
    width: usize,
    height: usize,
) -> Result<SubframeDownsample> {
    match instrument {
        Instrument::MslMastcamLeft => Ok(SubframeDownsample::from_tuple(
            get_expected_subframing_mast_left(width, height),
        )),
        Instrument::MslMastcamRight => Ok(SubframeDownsample::from_tuple(
            get_expected_subframing_mast_right(width, height),
        )),
        _ => Err(anyhow!("Not a MastCam instrument")),
    }
}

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
            info!("Output file exists, skipping. ({})", out_file);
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

        let mut subframing =
            get_expected_subframing(instrument, raw.image.width, raw.image.height)?;

        let lut = decompanding::get_ilt_for_instrument(instrument).unwrap();
        let data_max = if cal_context.apply_ilt {
            info!("Decompanding...");
            raw.decompand(&lut);
            lut.max() as f32
        } else {
            255.0
        };

        if raw.image.is_grayscale() {
            info!("Image appears to be grayscale, applying debayering...");
            raw.debayer_with_method(cal_context.debayer_method);
        }

        info!("Loading calibration frames...");
        let mut inpaint_mask = inpaintmask::load_mask(instrument).unwrap();
        let mut flat = flatfield::load_flat(instrument).unwrap();

        info!("Applying subframing to flat...");
        flat.image.crop(
            subframing.subframe.start_sample - 1,
            subframing.subframe.start_line - 1,
            subframing.subframe.width,
            subframing.subframe.height,
        );

        info!("Applying subframing to inpaint mask...");
        inpaint_mask = inpaint_mask.get_subframe(
            subframing.subframe.start_sample - 1,
            subframing.subframe.start_line - 1,
            subframing.subframe.width,
            subframing.subframe.height,
        )?;

        info!("Flatfielding...");
        if raw.image.get_mode() == ImageMode::U8BIT {
            flat.image
                .normalize_to_12bit_with_max(lut.max() as f32, 255.0);
            flat.compand(&lut);
        }

        info!(
            "Raw: {}/{}, Flat: {}/{}",
            raw.image.width, raw.image.height, flat.image.width, flat.image.height
        );

        // Catch some subframing edge cases
        // if flat.image.width > raw.image.width {
        //     let x = (flat.image.width - raw.image.width) / 2;
        //     let y = (flat.image.height - raw.image.height) / 2;
        //     vprintln!(
        //         "Cropping flat/inpaint mask with x/y/width/height: {},{} {}x{}",
        //         x,
        //         y,
        //         raw.image.width,
        //         raw.image.height
        //     );
        //     flat.image.crop(x, y, raw.image.width, raw.image.height);
        //     inpaint_mask = inpaint_mask
        //         .get_subframe(x, y, raw.image.width, raw.image.height)
        //         .unwrap();
        // }

        info!("Applying inpaint...");
        flat.apply_inpaint_fix_with_mask(&inpaint_mask)?;

        info!("Applying flatfield...");
        raw.flatfield_with_flat(&flat);

        info!("Inpainting...");
        raw.apply_inpaint_fix_with_mask(&inpaint_mask)?;

        info!("Applying color weights...");
        raw.apply_weight(
            cal_context.red_scalar,
            cal_context.green_scalar,
            cal_context.blue_scalar,
        );

        if cal_context.color_noise_reduction && cal_context.color_noise_reduction_amount > 0 {
            info!("Color noise reduction...");
            raw.image
                .reduce_color_noise(cal_context.color_noise_reduction_amount);
        }

        if cal_context.srgb_color_correction {
            info!("Applying sRGB color conversion");
            raw.image
                .convert_colorspace(color::ColorSpaceType::RGB, color::ColorSpaceType::sRGB)?;
        }

        if cal_context.decorrelate_color {
            info!("Normalizing with decorrelated colors...");
            raw.image.normalize_to_16bit_decorrelated();
        } else {
            info!("Normalizing with correlated colors...");
            raw.image.normalize_to_16bit_with_max(data_max);
        }

        info!("Crop out dark pixels...");
        if cal_context.auto_subframing && raw.image.width == 1536 {
            raw.image.crop(161, 0, 1328, raw.image.height);
            subframing.subframe.start_sample += 161;
        } else if cal_context.auto_subframing
            && ((raw.image.width == 1600 && raw.image.height == 1200)
                || (raw.image.width == 1648 && raw.image.height == 1200))
        {
            raw.image.crop(125, 13, 1328, 1184);
            subframing.subframe.start_sample = 125;
            subframing.subframe.start_line = 13;
            subframing.subframe.width = 1328;
            subframing.subframe.height = 1184;
        } else if cal_context.auto_subframing {
            // A basic default cropping to get rid of telemetry pixels
            raw.image
                .crop(3, 3, raw.image.width - 6, raw.image.height - 6);
            subframing.subframe.start_sample = 4;
            subframing.subframe.start_line = 4;
            subframing.subframe.width = raw.image.width - 6;
            subframing.subframe.height = raw.image.height - 6;
        }

        info!("Apply subframing to metadata...");
        // Clone the metadata, modify the subframing, and reapply it to the image
        let mut rover_metadata = match raw.metadata.as_surface() {
            Some(md) => md.clone(),
            None => return cal_fail(cal_context, &out_file),
        };
        rover_metadata.subframe_rect = Some(subframing.subframe);

        rover_metadata.scale_factor = subframing.scale_factor as u32;
        raw.metadata.mission = crate::metadata::MissionMetadata::Surface(rover_metadata);

        info!("Writing to disk...");
        raw.update_history();
        match raw.save(&out_file) {
            Ok(_) => cal_ok(cal_context, &out_file),
            Err(why) => {
                error!("Error saving file: {}", why);
                cal_fail(cal_context, &out_file)
            }
        }
    }
}

register_calibrator!("MSL MastCam", MslMastcam);
