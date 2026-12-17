use crate::{basic_calibrator, calibrate::InstrumentRequirements, enums::Instrument};

basic_calibrator!(
    "Mars2020 EDL Cameras",
    Instrument::M20EdlRdcam,
    InstrumentRequirements {
        debayer: true,
        ilt: true,
        ..Default::default()
    }
);
