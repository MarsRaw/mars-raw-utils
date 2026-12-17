use crate::{
    basic_calibrator,
    calibrate::{AutoSubframe, InstrumentRequirements},
    enums::Instrument,
};

basic_calibrator!(
    "Mars2020 SHERLOC ACI",
    Instrument::M20SherlocAci,
    InstrumentRequirements {
        force_auto_subframe: true,
        auto_subframe: Some(AutoSubframe { rows: 2, cols: 23 }),
        ..Default::default()
    }
);
