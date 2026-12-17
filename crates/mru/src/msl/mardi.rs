use crate::{
    basic_calibrator,
    calibrate::{AutoSubframe, InstrumentRequirements},
    enums::Instrument,
};

basic_calibrator!(
    "MSL Mars Descent Imager",
    Instrument::MslMARDI,
    InstrumentRequirements {
        ilt: true,
        force_auto_subframe: true,
        auto_subframe: Some(AutoSubframe { rows: 6, cols: 24 }),
        ..Default::default()
    }
);
