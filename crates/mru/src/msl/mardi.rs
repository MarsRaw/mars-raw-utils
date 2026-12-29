use crate::{
    auto_subframe, basic_calibrator, calibration::calibrate::InstrumentRequirements,
    enums::Instrument,
};

basic_calibrator!(
    "MSL Mars Descent Imager",
    InstrumentRequirements {
        ilt: true,
        force_auto_subframe: true,
        auto_subframe: auto_subframe!(6, 24),
        ..Default::default()
    },
    Instrument::MslMARDI,
);
