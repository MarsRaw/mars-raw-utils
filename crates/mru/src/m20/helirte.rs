use crate::{
    calibration::calibrate::InstrumentRequirements, default_calibrator, enums::Instrument,
};

default_calibrator!("Mars2020 Ingenuity RTE Camera", Instrument::M20HeliRte);
