use crate::{
    auto_subframe, basic_calibrator, calibration::calibrate::InstrumentRequirements,
    enums::Instrument,
};

basic_calibrator!(
    "Mars2020 SuperCam",
    InstrumentRequirements {
        destretch: true,
        debayer: true,
        alpha_mask: true,
        ilt: true,
        auto_subframe: auto_subframe!(1, 1),
        force_auto_subframe: true,
        ..Default::default()
    },
    Instrument::M20SuperCam
);
