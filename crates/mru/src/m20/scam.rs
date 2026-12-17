use crate::{
    basic_calibrator,
    calibrate::{AutoSubframe, InstrumentRequirements},
    enums::Instrument,
};

basic_calibrator!(
    "Mars2020 SuperCam",
    Instrument::M20SuperCam,
    InstrumentRequirements {
        destretch: true,
        debayer: true,
        alpha_mask: true,
        ilt: true,
        auto_subframe: Some(AutoSubframe { rows: 1, cols: 1 }),
        force_auto_subframe: true,
        ..Default::default()
    }
);
