use crate::{
    basic_calibrator,
    calibrate::{AutoSubframe, InstrumentRequirements},
    enums::Instrument,
};

basic_calibrator!(
    "Mars2020 SkyCam",
    Instrument::M20SkyCam,
    InstrumentRequirements {
        force_auto_subframe: true,
        auto_subframe: Some(AutoSubframe { rows: 1, cols: 18 }),
        ..Default::default()
    }
);
