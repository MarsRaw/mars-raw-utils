use crate::{
    auto_subframe, basic_calibrator, bias_determinate,
    calibration::calibrate::InstrumentRequirements,
    calibration_overrides,
    enums::Instrument,
    metadata::MissionMetadata::{self, Surface},
};
use anyhow::anyhow;
use sciimg::camera::cahvore::linearity;

basic_calibrator!(
    "Mars2020 Engineering and Navigation Cameras",
    InstrumentRequirements {
        debayer: true,
        ilt: true,
        alpha_mask: true,
        force_auto_subframe: false,
        apply_dct_coefficient_fix: false,
        auto_subframe: auto_subframe!(2, 2),
        auto_subframe_determinate: None,
        use_subframe_determinate_if_no_subframe_rect: false,
        expected_subframing_determinate: None,
        overrides_before: calibration_overrides!(|raw| {
            match &mut raw.metadata.mission {
                MissionMetadata::Surface(md) => {
                    md.camera_model_component_list.linearity = linearity::LINEARITY_FISHEYE
                }
                _ => {
                    return Err(anyhow!(
                        "Received nonsurface metadata when surface (rover) metadata was expected"
                    ));
                }
            };
            Ok(())
        }),
        overrides_after: calibration_overrides!(|raw| {
            let mut rover_metadata = match raw.metadata.as_surface() {
                Some(md) => md.clone(),
                None => {
                    return Err(anyhow!(
                        "Error: Failed to clone surface metadata on a surface mission image"
                    ));
                }
            };
            rover_metadata.scale_factor = 1;
            raw.metadata.mission = Surface(rover_metadata);
            Ok(())
        }),
        bias_determinate: bias_determinate!(|instrument| { get_bias_for_instrument(instrument) }),
        ..Default::default()
    },
    Instrument::M20FrontHazLeft,
    Instrument::M20FrontHazRight,
    Instrument::M20NavcamLeft,
    Instrument::M20NavcamRight,
    Instrument::M20RearHazLeft,
    Instrument::M20RearHazRight
);

// This really shouldn't be hardcoded
fn get_bias_for_instrument(instrument: Instrument) -> Option<f32> {
    match instrument {
        Instrument::M20NavcamLeft => Some(133.0),
        Instrument::M20NavcamRight => Some(132.0),
        Instrument::M20FrontHazLeft => Some(151.0),
        Instrument::M20FrontHazRight => Some(148.0),
        Instrument::M20RearHazLeft => Some(118.0),
        Instrument::M20RearHazRight => Some(132.0),
        _ => None,
    }
}
