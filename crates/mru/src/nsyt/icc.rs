use crate::{
    basic_calibrator,
    calibrate::{AutoSubframe, InstrumentRequirements},
    enums::Instrument,
};

basic_calibrator!(
    "Insight Instrument Context Camera",
    Instrument::NsytICC,
    InstrumentRequirements {
        ilt: true,
        force_auto_subframe: true,
        auto_subframe: Some(AutoSubframe { rows: 3, cols: 3 }),
        ..Default::default()
    }
);
