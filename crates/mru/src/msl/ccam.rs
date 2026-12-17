use crate::{basic_calibrator, calibrate::InstrumentRequirements, enums::Instrument};

basic_calibrator!(
    "MSL ChemCam",
    InstrumentRequirements {
        alpha_mask: true,
        ..Default::default()
    },
    Instrument::MslChemCam,
);
