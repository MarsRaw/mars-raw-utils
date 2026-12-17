use crate::{
    basic_calibrator,
    calibrate::{AutoSubframe, InstrumentRequirements},
    enums::Instrument,
};

basic_calibrator!(
    "Psyche Camera A",
    Instrument::PsycheCameraA,
    InstrumentRequirements {
        ilt: true,
        dark_signal_correction: true,
        dsc_required_pixel_width: 1648,
        dark_reference_column_width: 15,
        force_auto_subframe: true,
        auto_subframe: Some(AutoSubframe { rows: 16, cols: 48 }),
        ..Default::default()
    }
);
