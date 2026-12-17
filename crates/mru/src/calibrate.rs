// use rayon::prelude::*;

use std::path::Path;

use crate::{
    calibfile,
    calprofile::CalProfile,
    decompanding::{self, LookUpTable},
    enums::{DownsampleScale, Instrument},
    flatfield, inpaintmask,
    marsimage::MarsImage,
    memcache::load_image,
    metadata::{self, MissionMetadata, Subframe},
    util,
};

use anyhow::{Result, anyhow, bail};
use sciimg::{color, imagebuffer::ImageBuffer, path};
use stump::CompleteStatus;

pub struct CompleteContext {
    pub status: CompleteStatus,
    pub cal_context: CalProfile,
    pub image_calibrated: Option<MarsImage>,
}

impl CompleteContext {
    pub fn new(
        status: CompleteStatus,
        cal_context: &CalProfile,
        image_calibrated: Option<MarsImage>,
    ) -> Self {
        CompleteContext {
            status,
            cal_context: cal_context.clone(),
            image_calibrated,
        }
    }
}

pub fn cal_warn(
    cal_context: &CalProfile,
    image_calibrated: Option<MarsImage>,
) -> Result<CompleteContext> {
    Ok(CompleteContext::new(
        CompleteStatus::WARN,
        cal_context,
        image_calibrated,
    ))
}

pub fn cal_ok(
    cal_context: &CalProfile,
    image_calibrated: Option<MarsImage>,
) -> Result<CompleteContext> {
    Ok(CompleteContext::new(
        CompleteStatus::OK,
        cal_context,
        image_calibrated,
    ))
}

// Note: This should *not* be used to suppress error messages (I had been)
pub fn cal_fail(cal_context: &CalProfile) -> Result<CompleteContext> {
    Ok(CompleteContext::new(
        CompleteStatus::FAIL,
        cal_context,
        None,
    ))
}

// The calibrators will use the 'inventory' crate to register themselves rather than the older method of manually hardwiring them with code here and in
// the prelude file. They'll continue to implement the Calibration trait, then use inventory::submit! and the Calibrator container (below).
// The calibration methods below will then, for each file, iterate through the available calibrators to find the one that works with the instrument
// associated with that file.
//
// Shortcut: Calibrators can use the register_calibrator macro using the pattern:
// register_calibrator!("MSL Navigation and Hazard Cameras", MslEcam);

pub trait Calibration: Send + Sync {
    fn accepts_instrument(&self, instrument: Instrument) -> bool;

    fn process_file(
        &self,
        raw_image: &MarsImage,
        cal_context: &CalProfile,
    ) -> Result<CompleteContext>;
}

fn get_instrument_from_metadata<P: AsRef<Path>>(input_file: P) -> Result<Instrument> {
    let metadata_file_path = util::replace_image_extension(input_file, "-metadata.json");
    let metadata = metadata::load_image_metadata(&metadata_file_path)?;
    metadata.instrument()
}

fn get_calibrator_for_instrument(instrument: Instrument) -> Option<DynCalibration> {
    for calibrator in inventory::iter::<Calibrator> {
        let calibrator_impl = (calibrator.make)();
        if calibrator_impl.accepts_instrument(instrument) {
            return Some(calibrator_impl);
        }
    }
    None
}

pub fn get_calibrator_names() -> Vec<String> {
    inventory::iter::<Calibrator>
        .into_iter()
        .map(|c| c.name.to_owned())
        .collect()
}

pub fn process_input_file_with_profiles<F: Fn(&str, CompleteContext)>(
    input_file: &str,
    only_new: bool,
    cal_profiles: &[CalProfile],
    on_cal_complete: F,
) -> Result<()> {
    let instrument = get_instrument_from_metadata(input_file)?;
    let calibrator = match get_calibrator_for_instrument(instrument) {
        Some(calibrator) => calibrator,
        None => {
            return Err(anyhow!(
                "Calibrator not found for instrument {:?}",
                instrument
            ));
        }
    };

    let raw_image = MarsImage::open(input_file)?;

    // Errors produced by the calibrators are handled by the passed-in handler.
    cal_profiles.iter().try_for_each(|cal_profile| {
        // Determine output file path
        let out_file_path = util::append_file_name(
            input_file,
            format!("-{}", cal_profile.filename_suffix).as_str(),
        );

        // If the output file already exists and the user only wants to calibrate new stuff, skip the calibration and report it as a warn.
        if path::file_exists(&out_file_path) && only_new {
            on_cal_complete(input_file, cal_warn(cal_profile, None)?)
        } else {
            // Run calibration
            let mut completed_context = match calibrator.process_file(&raw_image, cal_profile) {
                Ok(cc) => cc,
                Err(why) => bail!("Error during image calibration: {:?}", why),
            };

            // If the returned context includes the calibrated image, save it to disk. If that save fails, return an error.
            if let Some(image_calibrated) = &mut completed_context.image_calibrated {
                match image_calibrated.save(&out_file_path) {
                    Ok(_) => info!("Calibrated image saved to {}", out_file_path),
                    Err(why) => {
                        error!("Error saving file: {}", why);
                        bail!("Error saving file: {}", why)
                    }
                }
            }

            // Use the callback so the CLI can output it's status notification
            on_cal_complete(input_file, completed_context);
        }

        Ok(())
    })?;

    Ok(())
}

type DynCalibration = Box<dyn Calibration>;

pub struct Calibrator {
    pub name: &'static str,
    pub make: fn() -> DynCalibration,
}

impl Calibrator {
    pub const fn new(name: &'static str, make: fn() -> DynCalibration) -> Self {
        Calibrator { name, make }
    }
}

inventory::collect!(Calibrator);

#[macro_export]
macro_rules! register_calibrator {
    ($name:expr, $calibrator:ident) => {
        inventory::submit! {
            $crate::calibrate::Calibrator::new($name, || Box::new($calibrator{}))
        }
    };
}

#[derive(Debug)]
pub struct AutoSubframe {
    pub rows: usize,
    pub cols: usize,
}

impl Default for AutoSubframe {
    fn default() -> Self {
        AutoSubframe { rows: 2, cols: 2 }
    }
}

#[derive(Debug, Default)]
pub struct InstrumentRequirements {
    pub debayer: bool,
    pub ilt: bool,
    pub force_auto_subframe: bool,
    pub auto_subframe: Option<AutoSubframe>,
    pub alpha_mask: bool,
    pub destretch: bool,
    pub dark_signal_correction: bool,
    pub dsc_required_pixel_width: usize,
    pub dark_reference_column_width: usize,
}

fn load_flat(
    instrument: Instrument,
    subframe_rect: &Option<Subframe>,
    scale_factor: u32,
) -> Result<Option<MarsImage>> {
    if calibfile::instrument_has_calibration_file_type(
        instrument,
        crate::enums::CalFileType::FlatField,
    ) {
        let mut flat = flatfield::load_flat(instrument)?;

        if let Some(rect) = &subframe_rect {
            flat.crop(
                (rect.start_sample - 1) / scale_factor as usize,
                (rect.start_line - 1) / scale_factor as usize,
                rect.width / scale_factor as usize,
                rect.height / scale_factor as usize,
            );

            info!("Flat cropped to {}x{}", flat.image.width, flat.image.height);
        }

        if scale_factor > 1 {
            flat = flat.downsample(DownsampleScale::from_num(scale_factor)?)?
        }

        Ok(Some(flat))
    } else {
        Ok(None)
    }
}

fn load_inpaint_mask(
    instrument: Instrument,
    subframe_rect: &Option<Subframe>,
    scale_factor: u32,
) -> Result<Option<ImageBuffer>> {
    if calibfile::instrument_has_calibration_file_type(
        instrument,
        crate::enums::CalFileType::InpaintMask,
    ) {
        let mut inpaint_mask = inpaintmask::load_mask(instrument)?;

        if let Some(rect) = &subframe_rect {
            inpaint_mask = inpaint_mask.get_subframe(
                (rect.start_sample - 1) / scale_factor as usize,
                (rect.start_line - 1) / scale_factor as usize,
                rect.width / scale_factor as usize,
                rect.height / scale_factor as usize,
            )?;

            info!(
                "Inpaint mask cropped to {}x{}",
                inpaint_mask.width, inpaint_mask.height
            );
        }

        // TODO: Downsample

        Ok(Some(inpaint_mask))
    } else {
        Ok(None)
    }
}

fn load_alpha_mask(
    instrument: Instrument,
    subframe_rect: &Option<Subframe>,
    scale_factor: u32,
) -> Result<Option<ImageBuffer>> {
    if calibfile::instrument_has_calibration_file_type(instrument, crate::enums::CalFileType::Mask)
    {
        let alpha_mask_path = calibfile::get_calibration_file_for_instrument(
            instrument,
            crate::enums::CalFileType::Mask,
        )?
        .to_string();

        let mut alpha_mask = load_image(alpha_mask_path)?.get_band(0).clone();

        if let Some(rect) = &subframe_rect {
            alpha_mask = alpha_mask.get_subframe(
                (rect.start_sample - 1) / scale_factor as usize,
                (rect.start_line - 1) / scale_factor as usize,
                rect.width / scale_factor as usize,
                rect.height / scale_factor as usize,
            )?;

            info!(
                "Alpha mask cropped to {}x{}",
                alpha_mask.width, alpha_mask.height
            );
        }

        // TODO: Downsample

        Ok(Some(alpha_mask))
    } else {
        Ok(None)
    }
}

fn load_lut(instrument: Instrument) -> Result<Option<LookUpTable>> {
    if calibfile::instrument_has_calibration_file_type(instrument, crate::enums::CalFileType::Lut) {
        Ok(Some(decompanding::get_ilt_for_instrument(instrument)?))
    } else {
        Ok(None)
    }
}

/// This implements a default calibrator handling flats, inpainting, LUT, color weights, decorrelation, debayering, sRGB correction, and color noise.
/// It is not meant to be called directly by a custom calibrator but instead configured using the basic_calibrator.
///
/// # Example:
///
/// ```
/// use crate::{
///     basic_calibrator,
///     calibrate::{AutoSubframe, InstrumentRequirements},
///     enums::Instrument,
/// };
/// basic_calibrator!(
///     "Mars2020 CacheCam",
///     Instrument::M20CacheCam,
///     InstrumentRequirements {
///         debayer: true,
///         ilt: true,
///         force_auto_subframe: true,
///         auto_subframe: Some(AutoSubframe { rows: 2, cols: 2 }),
///         ..Default::default()
///     }
/// );
/// ```
pub fn apply_basic_calibration_surface(
    raw_input: &MarsImage,
    cal_context: &CalProfile,
    requirements: &InstrumentRequirements,
) -> Result<MarsImage> {
    let mut raw = raw_input.to_owned();

    let image_started_grayscale = raw.image.is_grayscale();

    let subframe_rect = match &raw.metadata.mission {
        MissionMetadata::Surface(surface_metadata) => surface_metadata.subframe_rect.clone(),
        MissionMetadata::Flight(flight_metadata) => flight_metadata.subframe_rect.clone(),
    };

    let scale_factor = if let Some(md) = raw.metadata.as_surface() {
        md.scale_factor
    } else {
        1
    };

    ///////////
    // Open Inpaint
    ///////////
    let mut flat = load_flat(raw.instrument, &subframe_rect, scale_factor)?;

    ///////////
    // Open Flat
    ///////////
    let inpaint_mask = load_inpaint_mask(raw.instrument, &subframe_rect, scale_factor)?;

    ///////////
    // Open Alpha Mask
    ///////////
    let alpha_mask = load_alpha_mask(raw.instrument, &subframe_rect, scale_factor)?;

    // Apply inpaint fix to flat before we apply the flat to the image.
    if let Some(mask) = &inpaint_mask
        && let Some(flat) = &mut flat
    {
        flat.apply_inpaint_fix_with_mask(mask)?;
    }

    ///////////
    // Open LUT
    ///////////
    let lut = load_lut(raw.instrument)?;

    ///////////
    // Start applying these calibrations
    ///////////

    // Destretch
    if requirements.destretch {
        info!("Destretching...");
        raw.destretch_image();
    }

    // Apply alpha mask
    if requirements.alpha_mask
        && let Some(alpha_mask) = &alpha_mask
    {
        raw.apply_alpha(alpha_mask);
        raw.image.set_using_alpha(true);
    }

    // Apply dark signal correction if the reference pixel columns are present.
    if requirements.dark_signal_correction
        && raw.image.width == requirements.dsc_required_pixel_width
    {
        info!(
            "Applying Dark Signal Correction. Reference column is {}",
            requirements.dark_reference_column_width
        );
        raw.dark_signal_correction_with_ref_cols(requirements.dark_reference_column_width);
    }

    // Apply LUT if a LUT is defined and the calibration profile calls for it
    let data_max = if let Some(lut) = &lut
        && (cal_context.apply_ilt || requirements.ilt)
    {
        info!("Decompanding...");
        raw.decompand(lut);
        lut.max() as f32
    } else {
        255.0
    };

    // Apply frame-transfer smear correction
    if (cal_context.desmear_epsilon - 0.0).abs() > f32::EPSILON {
        info!(
            "Applying CCD frame-transfer smear correction with epsilon of {}",
            cal_context.desmear_epsilon
        );
        raw.desmear_ccd_image(cal_context.desmear_epsilon);
    } // else, don't bother

    // Apply flat
    if let Some(flat) = &flat {
        info!("Applying flatfield...");
        raw.flatfield_with_flat(flat);
    }

    // Apply inpainting
    if let Some(mask) = &inpaint_mask {
        info!("Inpainting...");
        raw.apply_inpaint_fix_with_mask(mask)?;
    }

    // Debayer if the image if grayscale and the calibration profile calls for it
    if image_started_grayscale && requirements.debayer {
        info!("Image appears to be grayscale, applying debayering...");
        raw.debayer_with_method(cal_context.debayer_method);
    }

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

    // If user requests the autosubframing or the requirements want it forced
    // ...And the auto subframe dimensions have been defined
    if (cal_context.auto_subframing || requirements.force_auto_subframe)
        && let Some(auto_subframe) = &requirements.auto_subframe
    {
        info!("Applying auto subframing...");
        let crop_to_width = raw.image.width - auto_subframe.cols * 2;
        let crop_to_height = raw.image.height - auto_subframe.rows * 2;
        raw.crop(
            auto_subframe.cols,
            auto_subframe.rows,
            crop_to_width,
            crop_to_height,
        );

        let new_subframe = if let Some(subframe) = &subframe_rect {
            let mut new_subframe = subframe.clone();
            new_subframe.height = crop_to_height;
            new_subframe.width = crop_to_width;
            new_subframe.start_line += auto_subframe.rows;
            new_subframe.start_sample += auto_subframe.cols;
            new_subframe
        } else {
            Subframe {
                start_sample: auto_subframe.cols,
                start_line: auto_subframe.rows,
                width: crop_to_width,
                height: crop_to_height,
            }
        };

        match &raw.metadata.mission {
            MissionMetadata::Surface(surface_metadata) => {
                let mut md = surface_metadata.clone();
                md.subframe_rect = Some(new_subframe);
                raw.metadata.mission = MissionMetadata::Surface(md);
            }
            MissionMetadata::Flight(flight_metadata) => {
                let mut md = flight_metadata.clone();
                md.subframe_rect = Some(new_subframe);
                raw.metadata.mission = MissionMetadata::Flight(md);
            }
        };
    }

    Ok(raw)
}

#[macro_export]
macro_rules! _basic_calibrator_inner {
    ($struct_name:ident, $name:expr,  $instrument:path, $requirements:expr) => {
        pub struct $struct_name {}

        impl $crate::calibrate::Calibration for $struct_name {
            fn accepts_instrument(&self, instrument: Instrument) -> bool {
                matches!(instrument, $instrument)
            }

            fn process_file(
                &self,
                raw_input: &$crate::marsimage::MarsImage,
                cal_context: &$crate::calprofile::CalProfile,
            ) -> anyhow::Result<$crate::calibrate::CompleteContext> {
                $crate::calibrate::cal_ok(
                    cal_context,
                    Some($crate::calibrate::apply_basic_calibration_surface(
                        raw_input,
                        cal_context,
                        &$requirements,
                    )?),
                )
            }
        }
        $crate::register_calibrator!($name, $struct_name);
    };
}

#[macro_export]
macro_rules! basic_calibrator {
    ($name:expr, $instrument:path, $requirements:expr) => {
        gensym::gensym! { $crate::_basic_calibrator_inner!{$name, $instrument, $requirements} }
    };
}

#[macro_export]
macro_rules! default_calibrator {
    ($name:expr, $instrument:path) => {
        gensym::gensym! { $crate::_basic_calibrator_inner!{$name, $instrument, InstrumentRequirements::default()} }
    };
}
