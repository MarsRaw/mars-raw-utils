use crate::{basic_calibrator, calibrate::InstrumentRequirements, enums::Instrument};

basic_calibrator!(
    "Mars2020 CacheCam",
    Instrument::M20CacheCam,
    InstrumentRequirements {
        debayer: true,
        ilt: true,
        ..Default::default()
    }
);
