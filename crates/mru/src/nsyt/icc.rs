use crate::{
    auto_subframe, basic_calibrator, calibration::calibrate::InstrumentRequirements,
    enums::Instrument,
};

basic_calibrator!(
    "Insight Instrument Context Camera",
    InstrumentRequirements {
        ilt: true,
        force_auto_subframe: true,
        auto_subframe: auto_subframe!(3, 3),
        ..Default::default()
    },
    Instrument::NsytICC,
);
