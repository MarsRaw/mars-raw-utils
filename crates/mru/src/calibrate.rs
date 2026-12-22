// use rayon::prelude::*;

use std::path::Path;

use crate::{calprofile::CalProfile, enums::Instrument, marsimage::MarsImage, metadata, util};

use anyhow::{Result, anyhow, bail};
use sciimg::{image::SaveImage, path};
// use sciimg::path;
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
