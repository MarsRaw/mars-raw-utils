use crate::{
    auto_subframe, basic_calibrator, calibration::calibrate::InstrumentRequirements,
    enums::Instrument,
};

basic_calibrator!(
    "Mars2020 SkyCam",
    InstrumentRequirements {
        force_auto_subframe: true,
        auto_subframe: auto_subframe!(1, 18),
        ..Default::default()
    },
    Instrument::M20SkyCam
);
