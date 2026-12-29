use std::path::Path;

use crate::{
    calibration::{
        calibfile,
        decompanding::{self, LookUpTable},
        profile::CalProfile,
    },
    enums::{CalFileType, Instrument},
    marsimage::MarsImage,
    memcache::load_image,
    metadata::{self, MissionMetadata, Subframe},
    subframing::SubframeDownsample,
    util,
};

use anyhow::{Result, anyhow, bail};
use sciimg::{
    color, image::Image, image::NormalizeImage, image::ResizableImage, image::SaveImage, path,
    resize::ResizeFilter,
};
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

pub fn get_calibrator_name_with_instrument_enums() -> Vec<(String, Instrument)> {
    inventory::iter::<Calibrator>
        .into_iter()
        .map(|c| (c.name.to_owned(), c.instrument))
        .collect()
}

pub fn process_input_file_with_profiles<P: AsRef<Path>, F: Fn(&P, CompleteContext)>(
    input_file: &P,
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
    pub instrument: Instrument,
    pub make: fn() -> DynCalibration,
}

impl Calibrator {
    pub const fn new(
        name: &'static str,
        instrument: Instrument,
        make: fn() -> DynCalibration,
    ) -> Self {
        Calibrator {
            name,
            instrument,
            make,
        }
    }
}

inventory::collect!(Calibrator);

#[macro_export]
macro_rules! register_calibrator {
    ($name:expr, $instrument:expr, $calibrator:ident) => {
        inventory::submit! {
            $crate::calibration::calibrate::Calibrator::new($name, $instrument, || Box::new($calibrator{}))
        }
    };
}

#[derive(Debug, Clone, Copy)]
pub struct AutoSubframe {
    pub start_line: usize,
    pub start_sample: usize,
}

impl Default for AutoSubframe {
    fn default() -> Self {
        AutoSubframe {
            start_line: 2,
            start_sample: 2,
        }
    }
}

struct FilenameModifications {
    modified_filename: String,
    has_scalefactor_change: bool,

    #[allow(unused)]
    has_motorcount_change: bool,
}

fn apply_filename_substitutions(
    scale_factor: u32,
    focal_mechanism_motor_count: u16,
    orig_filename: &str,
) -> FilenameModifications {
    FilenameModifications {
        modified_filename: orig_filename
            .replace("-scalefactor-", &format!("sf{}", scale_factor))
            .replace(
                "-motorcount-",
                &format!("{:04}", focal_mechanism_motor_count),
            ),
        has_scalefactor_change: orig_filename.contains("-scalefactor-"),
        has_motorcount_change: orig_filename.contains("-motorcount-"),
    }
}

// These "determinate" functions allow each instrument to inject custom or single-use code
// into the calibrator. For example, MSL Mastcam is the only instrument that doesn't include
// subframe_rect. By using `ExpectedSubframingDeterminate`, MastCam can inject subframing
// based on custom logic and expected subframe dimensions. The determinate continues to
// exist for MastCam and any future instrument which may require it, while reducing the overall
// complexity of the calibrator by not including that code by default.

pub type CalibrationOverrides = Option<Box<dyn Fn(&mut MarsImage) -> Result<()>>>;
pub type AutoSubframeDeterminate = Option<Box<dyn Fn(Instrument, usize, usize) -> AutoSubframe>>;
pub type ExpectedSubframingDeterminate =
    Option<Box<dyn Fn(Instrument, usize, usize) -> Result<SubframeDownsample>>>;
pub type BiasDeterminate = Option<Box<dyn Fn(Instrument) -> Option<f32>>>;

#[derive(Default)]
pub struct InstrumentRequirements {
    /// Allows for custom logic to be executed on a raw file before calibration commences.
    pub overrides_before: CalibrationOverrides,

    pub debayer: bool,
    pub ilt: bool,

    pub force_auto_subframe: bool,
    pub auto_subframe: Option<AutoSubframe>,

    /// If the requirements call for auto subframing, either we use the auto_subframe, or if that's None we can use a more dynamic determinate
    pub auto_subframe_determinate: AutoSubframeDeterminate,

    pub alpha_mask: bool,
    pub destretch: bool,
    pub dark_signal_correction: bool,
    pub dsc_required_pixel_width: usize,
    pub dark_reference_column_width: usize,

    pub apply_dct_coefficient_fix: bool,
    pub use_subframe_determinate_if_no_subframe_rect: bool,

    /// Allows an instrument to guess the values for subframe_rect based on current dimensions
    pub expected_subframing_determinate: ExpectedSubframingDeterminate,

    /// Allows an instrument(s) definition to provide a bias value based on the specific instrument
    pub bias_determinate: BiasDeterminate,

    /// Allows for custom logic to be executed on a raw file after calibration completes but before the file is saved out.
    pub overrides_after: CalibrationOverrides,
}

fn load_calibration_file(
    instrument: Instrument,
    file_type: CalFileType,
    subframe_rect: &Option<Subframe>,
    scale_factor: u32,
    focal_mechanism_motor_count: u16,
    resize_filter: ResizeFilter,
) -> Result<Option<Image>> {
    if calibfile::instrument_has_calibration_file_type(instrument, file_type) {
        let flat_path = calibfile::get_calibration_file_for_instrument(instrument, file_type)?;

        let modded_filename =
            apply_filename_substitutions(scale_factor, focal_mechanism_motor_count, &flat_path);

        let mut flat = load_image(&modded_filename.modified_filename)?;

        if scale_factor > 1 && !modded_filename.has_scalefactor_change {
            info!("Applying downscale factor of {}", scale_factor);
            let d_w = flat.width / scale_factor as usize;
            let d_h = flat.height / scale_factor as usize;
            info!(
                "Downscaling calibration file to {}x{} (raw image dimensions: {}x{})",
                d_w, d_h, flat.width, flat.height
            );

            flat.resize_to_with_filter(d_w, d_h, resize_filter)?;
        }

        if let Some(rect) = &subframe_rect {
            flat.crop(
                (rect.start_sample - 1) / scale_factor as usize,
                (rect.start_line - 1) / scale_factor as usize,
                rect.width / scale_factor as usize,
                rect.height / scale_factor as usize,
            );

            info!("Calibration file cropped to {}x{}", flat.width, flat.height);
        }

        Ok(Some(flat))
    } else {
        Ok(None)
    }
}

fn load_flat(
    instrument: Instrument,
    subframe_rect: &Option<Subframe>,
    scale_factor: u32,
    focal_mechanism_motor_count: u16,
) -> Result<Option<Image>> {
    load_calibration_file(
        instrument,
        CalFileType::FlatField,
        subframe_rect,
        scale_factor,
        focal_mechanism_motor_count,
        ResizeFilter::Lanczos3,
    )
}

fn load_inpaint_mask(
    instrument: Instrument,
    subframe_rect: &Option<Subframe>,
    scale_factor: u32,
    focal_mechanism_motor_count: u16,
) -> Result<Option<Image>> {
    load_calibration_file(
        instrument,
        CalFileType::InpaintMask,
        subframe_rect,
        scale_factor,
        focal_mechanism_motor_count,
        ResizeFilter::Nearest,
    )
}

fn load_alpha_mask(
    instrument: Instrument,
    subframe_rect: &Option<Subframe>,
    scale_factor: u32,
    focal_mechanism_motor_count: u16,
) -> Result<Option<Image>> {
    load_calibration_file(
        instrument,
        CalFileType::Mask,
        subframe_rect,
        scale_factor,
        focal_mechanism_motor_count,
        ResizeFilter::Nearest,
    )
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
/// use mru::{
///     basic_calibrator,
///     calibration::calibrate::{AutoSubframe, InstrumentRequirements},
///     enums::Instrument,
/// };
/// basic_calibrator!(
///     "Mars2020 CacheCam",
///     InstrumentRequirements {
///         debayer: true,
///         ilt: true,
///         force_auto_subframe: true,
///         auto_subframe: Some(AutoSubframe { start_line: 2, start_sample: 2 }),
///         ..Default::default()
///     },
///     Instrument::M20CacheCam
/// );
/// ```
pub fn apply_basic_calibration_surface(
    raw_input: &MarsImage,
    cal_context: &CalProfile,
    requirements: &InstrumentRequirements,
) -> Result<MarsImage> {
    let mut raw = raw_input.to_owned();

    // We allow individual instruments to define some extra logic to be run on a raw image before and after the calibration.
    // This is the 'before' part...
    if let Some(overrides_before) = &requirements.overrides_before {
        overrides_before(&mut raw)?;
    }

    if requirements.apply_dct_coefficient_fix {
        raw.reload_with_dct_coefficient_fix()?;
    }

    let image_started_grayscale = raw.image.is_grayscale();

    let mut subframe_rect = match &raw.metadata.mission {
        MissionMetadata::Surface(surface_metadata) => surface_metadata.subframe_rect.clone(),
        MissionMetadata::Flight(flight_metadata) => flight_metadata.subframe_rect.clone(),
    };

    let mut scale_factor = if let Some(md) = raw.metadata.as_surface() {
        md.scale_factor
    } else {
        1
    };

    let focal_mechanism_motor_count = if let Some(md) = raw.metadata.as_surface() {
        md.focus_mechanism_motor_count.unwrap_or_default()
    } else {
        0
    };

    // We give the options for individual instruments to define an expected set of subframing if that subframing is generally
    // excluded from the NASA metadata.
    if subframe_rect.is_none()
        && requirements.use_subframe_determinate_if_no_subframe_rect
        && let Some(expected_subframing_determinate) = &requirements.expected_subframing_determinate
    {
        let expected_subframing =
            expected_subframing_determinate(raw.instrument, raw.image.width, raw.image.height)?;

        subframe_rect = Some(Subframe {
            start_sample: expected_subframing.subframe.start_sample,
            start_line: expected_subframing.subframe.start_line,
            width: expected_subframing.subframe.width,
            height: expected_subframing.subframe.height,
        });

        scale_factor = expected_subframing.scale_factor;
    } else if subframe_rect.is_none()
        && requirements.use_subframe_determinate_if_no_subframe_rect
        && requirements.expected_subframing_determinate.is_none()
    {
        return Err(anyhow!(
            "Programmer Error: No subframe_rect in metadata and instrument requires use of determinate. Determinate not defined."
        ));
    }

    ///////////
    // Open Inpaint
    ///////////
    let mut flat = load_flat(
        raw.instrument,
        &subframe_rect,
        scale_factor,
        focal_mechanism_motor_count,
    )?;

    ///////////
    // Open Flat
    ///////////
    let inpaint_mask = load_inpaint_mask(
        raw.instrument,
        &subframe_rect,
        scale_factor,
        focal_mechanism_motor_count,
    )?;

    ///////////
    // Open Alpha Mask
    ///////////
    let alpha_mask = load_alpha_mask(
        raw.instrument,
        &subframe_rect,
        scale_factor,
        focal_mechanism_motor_count,
    )?;

    // Apply inpaint fix to flat before we apply the flat to the image.
    if let Some(mask) = &inpaint_mask
        && let Some(flat) = &mut flat
    {
        flat.apply_inpaint_fix(mask.get_band(0));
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
        info!("Applying alpha mask...");
        raw.apply_alpha(alpha_mask.get_band(0));
        raw.image.set_using_alpha(true);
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

    if let Some(bias_determinate) = &requirements.bias_determinate {
        let bias = bias_determinate(raw.instrument);
        if let Some(bias) = bias {
            info!("Applying Bias Subtraction of {}...", bias);
            raw.image.apply_bias_subtraction(bias);
        }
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

    // Debayer if the image if grayscale and the calibration profile calls for it
    if image_started_grayscale && requirements.debayer {
        info!("Image appears to be grayscale, applying debayering...");
        raw.debayer_with_method(cal_context.debayer_method);
    }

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

    // // Apply inpainting
    if let Some(mask) = &inpaint_mask {
        info!("Inpainting...");
        raw.apply_inpaint_fix_with_mask(mask.get_band(0))?;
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

    if cal_context.hot_pixel_detection_threshold > 0.0 {
        info!(
            "Hot pixel correction with variance threshold {}...",
            cal_context.hot_pixel_detection_threshold
        );
        raw.hot_pixel_correction(
            cal_context.hot_pixel_window_size,
            cal_context.hot_pixel_detection_threshold,
        );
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
    if cal_context.auto_subframing || requirements.force_auto_subframe {
        let auto_subframe = if let Some(auto_subframe) = &requirements.auto_subframe {
            auto_subframe.to_owned()
        } else if let Some(auto_subframe_determinate) = &requirements.auto_subframe_determinate {
            auto_subframe_determinate(raw.instrument, raw.image.width, raw.image.height)
        } else {
            AutoSubframe::default()
        };

        info!("Applying auto subframing...");
        let crop_to_width = raw.image.width - auto_subframe.start_sample * 2;
        let crop_to_height = raw.image.height - auto_subframe.start_line * 2;
        raw.crop(
            auto_subframe.start_sample,
            auto_subframe.start_line,
            crop_to_width,
            crop_to_height,
        );

        let new_subframe = if let Some(subframe) = &subframe_rect {
            let mut new_subframe = subframe.clone();
            new_subframe.height = crop_to_height;
            new_subframe.width = crop_to_width;
            new_subframe.start_line += auto_subframe.start_line;
            new_subframe.start_sample += auto_subframe.start_sample;
            new_subframe
        } else {
            Subframe {
                start_sample: auto_subframe.start_sample,
                start_line: auto_subframe.start_line,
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

    // We allow individual instruments to define some extra logic to be run on a raw image before and after the calibration.
    // This is the 'after' part...
    if let Some(overrides_after) = &requirements.overrides_after {
        overrides_after(&mut raw)?;
    }

    Ok(raw)
}

#[macro_export]
macro_rules! _basic_calibrator_inner {
    ($struct_name:ident, $name:expr,  $instrument:path, $requirements:expr) => {
        pub struct $struct_name {}

        impl $crate::calibration::calibrate::Calibration for $struct_name {
            fn accepts_instrument(&self, instrument: Instrument) -> bool {
                matches!(instrument, $instrument)
            }

            fn process_file(
                &self,
                raw_input: &$crate::marsimage::MarsImage,
                cal_context: &$crate::calibration::profile::CalProfile,
            ) -> anyhow::Result<$crate::calibration::calibrate::CompleteContext> {
                $crate::calibration::calibrate::cal_ok(
                    cal_context,
                    Some(
                        $crate::calibration::calibrate::apply_basic_calibration_surface(
                            raw_input,
                            cal_context,
                            &$requirements,
                        )?,
                    ),
                )
            }
        }
        $crate::register_calibrator!($name, $instrument, $struct_name);
    };
}

#[macro_export]
macro_rules! basic_calibrator {
    ($name:expr, $requirements:expr, $( $instrument:path ),* $(,)?) => {
        $(
            gensym::gensym! { $crate::_basic_calibrator_inner!{$name, $instrument, $requirements} }
        )*
    };
}

#[macro_export]
macro_rules! default_calibrator {
    ($name:expr, $( $instrument:path ),* $(,)?) => {
        $(
            gensym::gensym! { $crate::_basic_calibrator_inner!{$name, $instrument, InstrumentRequirements::default()} }
        )*
    };
}

#[macro_export]
macro_rules! _calibrator_callback_option_box {
    ($closure:expr) => {
        Some(Box::new($closure))
    };
}

#[macro_export]
macro_rules! calibration_overrides {
    ($closure:expr) => {
        $crate::_calibrator_callback_option_box!($closure)
    };
}

#[macro_export]
macro_rules! auto_subframe_determinate {
    ($closure:expr) => {
        $crate::_calibrator_callback_option_box!($closure)
    };
}

#[macro_export]
macro_rules! expected_subframing_determinate {
    ($closure:expr) => {
        $crate::_calibrator_callback_option_box!($closure)
    };
}

#[macro_export]
macro_rules! bias_determinate {
    ($closure:expr) => {
        $crate::_calibrator_callback_option_box!($closure)
    };
}

#[macro_export]
macro_rules! auto_subframe {
    ($start_line:expr, $start_sample:expr) => {
        Some($crate::calibration::calibrate::AutoSubframe {
            start_line: $start_line,
            start_sample: $start_sample,
        })
    };
}
