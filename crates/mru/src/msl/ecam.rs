use crate::{
    auto_subframe, basic_calibrator, calibration::calibrate::InstrumentRequirements,
    calibration_overrides, enums::Instrument, metadata::MissionMetadata,
};

use sciimg::camera::cahvore::linearity;

use anyhow::anyhow;

basic_calibrator!(
    "MSL Navigation and Hazard Cameras",
    InstrumentRequirements {
        overrides_before: calibration_overrides!(|raw| {
            // Override default linearity
            match &mut raw.metadata.mission {
                MissionMetadata::Surface(md) => {
                    md.camera_model_component_list.linearity = linearity::LINEARITY_PERSPECTIVE
                }
                _ => {
                    return Err(anyhow!(
                        "Received nonsurface metadata when surface (rover) metadata was expected"
                    ));
                }
            };

            Ok(())
        }),
        force_auto_subframe: true,
        auto_subframe: auto_subframe!(2, 2),
        ..Default::default()
    },
    Instrument::MslNavCamLeft,
    Instrument::MslNavCamRight,
    Instrument::MslFrontHazLeft,
    Instrument::MslFrontHazRight,
    Instrument::MslRearHazLeft,
    Instrument::MslRearHazRight
);
