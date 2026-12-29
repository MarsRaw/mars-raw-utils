use crate::{basic_calibrator, calibration::calibrate::InstrumentRequirements, enums::Instrument};

basic_calibrator!(
    "Mars2020 EDL Cameras",
    InstrumentRequirements {
        debayer: true,
        ilt: true,
        ..Default::default()
    },
    Instrument::M20EdlRdcam
);
