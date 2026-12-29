use crate::{
    auto_subframe, basic_calibrator, calibration::calibrate::InstrumentRequirements,
    enums::Instrument,
};

basic_calibrator!(
    "Psyche Camera B",
    InstrumentRequirements {
        ilt: true,
        dark_signal_correction: true,
        dsc_required_pixel_width: 1648,
        dark_reference_column_width: 15,
        force_auto_subframe: true,
        auto_subframe: auto_subframe!(16, 48),
        ..Default::default()
    },
    Instrument::PsycheCameraB,
);
