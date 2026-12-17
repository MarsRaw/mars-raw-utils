use crate::{basic_calibrator, calibrate::InstrumentRequirements, enums::Instrument};

basic_calibrator!(
    "MSL ChemCam",
    Instrument::MslChemCam,
    InstrumentRequirements {
        alpha_mask: true,
        ..Default::default()
    }
);
