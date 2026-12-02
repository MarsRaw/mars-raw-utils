// use rayon::prelude::*;

use std::path::Path;

use crate::{calprofile::CalProfile, enums::Instrument, metadata, util};

use anyhow::{Result, anyhow};
// use sciimg::path;
use stump::CompleteStatus;

pub struct CompleteContext {
    pub status: CompleteStatus,
    pub cal_context: CalProfile,
    pub source_filename: String,
}

impl CompleteContext {
    pub fn new(status: CompleteStatus, cal_context: &CalProfile, source_filename: &str) -> Self {
        CompleteContext {
            status,
            cal_context: cal_context.clone(),
            source_filename: source_filename.to_owned(),
        }
    }
}

pub fn cal_warn(cal_context: &CalProfile, source_filename: &str) -> Result<CompleteContext> {
    Ok(CompleteContext::new(
        CompleteStatus::WARN,
        cal_context,
        source_filename,
    ))
}

pub fn cal_ok(cal_context: &CalProfile, source_filename: &str) -> Result<CompleteContext> {
    Ok(CompleteContext::new(
        CompleteStatus::OK,
        cal_context,
        source_filename,
    ))
}

pub fn cal_fail(cal_context: &CalProfile, source_filename: &str) -> Result<CompleteContext> {
    Ok(CompleteContext::new(
        CompleteStatus::FAIL,
        cal_context,
        source_filename,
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

    fn process_with_profile(
        &self,
        input_file: &str,
        only_new: bool,
        profile: &CalProfile,
    ) -> Result<CompleteContext> {
        self.process_file(input_file, profile, only_new)
    }

    fn process_file(
        &self,
        input_file: &str,
        cal_context: &CalProfile,
        only_new: bool,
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

pub fn process_input_file_with_profiles<F: Fn(&str, Result<CompleteContext>)>(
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

    // Errors produced by the calibrators are handled by the passed-in handler.
    cal_profiles.iter().for_each(|cal_profile| {
        on_cal_complete(
            input_file,
            calibrator.process_with_profile(input_file, only_new, cal_profile),
        )
    });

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
