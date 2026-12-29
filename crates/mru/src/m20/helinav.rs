use crate::{
    calibration::calibrate::InstrumentRequirements, default_calibrator, enums::Instrument,
};

default_calibrator!(
    "Mars2020 Ingenuity Navigation Cameras",
    Instrument::M20HeliNav
);
