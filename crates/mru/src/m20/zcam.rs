use crate::calibration::calibrate::InstrumentRequirements;
use crate::metadata::MissionMetadata;
use crate::{auto_subframe, basic_calibrator, calibration_overrides};
use crate::{enums::Instrument, util};

use sciimg::prelude::*;

use anyhow::Result;
use anyhow::anyhow;

basic_calibrator!(
    "Mars2020 MastCam-Z",
    InstrumentRequirements {
        debayer: true,
        ilt: true,
        auto_subframe: auto_subframe!(9, 29),
        dark_signal_correction: true,
        dsc_required_pixel_width: 1648,
        dark_reference_column_width: 15,
        overrides_before: calibration_overrides!(|raw| {
            let camera_model_component_list = if let Some(md) = raw.metadata.as_surface() {
                md.camera_model_component_list.clone()
            } else {
                Cahvore::default()
            };

            let focal_length: f32 =
                match focal_length_from_file_name(&raw.file_path.clone().unwrap_or_default()) {
                    Ok(fl) => fl,
                    Err(_) => {
                        if let Ok(fl) = focal_length_from_cahvor(&camera_model_component_list) {
                            fl
                        } else {
                            return Err(anyhow!("Unable to determine zcam focal length"));
                        }
                    }
                };

            let motor_stop = motor_stop_from_focal_length(focal_length);

            match &mut raw.metadata.mission {
                MissionMetadata::Surface(md) => {
                    md.focal_length = Some(focal_length);
                    md.focus_mechanism_motor_count = Some(motor_stop);
                }
                _ => {
                    return Err(anyhow!(
                        "Received nonsurface metadata when surface (rover) metadata was expected"
                    ));
                }
            }
            Ok(())
        }),
        ..Default::default()
    },
    Instrument::M20MastcamZLeft,
    Instrument::M20MastcamZRight
);

pub const MASTCAMZ_PIXEL_SIZE_MM: f32 = 0.0074;
pub const FOCAL_STOPS: [f32; 7] = [26.0, 34.0, 48.0, 63.0, 79.0, 100.0, 110.0];
pub const MOTOR_COUNT_STOPS: [u16; 7] = [0, 2448, 3834, 5196, 6720, 8652, 9600];

pub fn focal_length_from_file_name(filename: &str) -> Result<f32> {
    let bn = path::basename(filename);

    if bn.len() < 48 {
        return Err(anyhow!("Filename is invalid M20/MCZ format"));
    }

    let subs = &bn[45..48];
    if util::string_is_valid_f32(subs) {
        Ok(subs.parse::<f32>().unwrap())
    } else {
        eprintln!("Found invalid focal length value: {}", subs);
        Err(anyhow!("Invalid value"))
    }
}

fn focal_length_from_cahvor(cahvor: &Cahvore) -> Result<f32> {
    Ok(cahvor.f() as f32) // Reconcile the type difference.
}

fn close_enough(a: f32, b: f32) -> bool {
    (a - b).abs() < 5.0
}

fn motor_stop_from_focal_length(fl: f32) -> u16 {
    for i in 1..FOCAL_STOPS.len() {
        if close_enough(fl, FOCAL_STOPS[i]) {
            return MOTOR_COUNT_STOPS[i];
        }
    }
    MOTOR_COUNT_STOPS[0]
}
