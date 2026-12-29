use crate::{
    auto_subframe_determinate, basic_calibrator,
    calibration::calibrate::{AutoSubframe, InstrumentRequirements},
    enums::Instrument,
    expected_subframing_determinate,
    metadata::Subframe,
    subframing::{SubframeDownsample, center_sensor_subframe},
};

basic_calibrator!(
    "MSL MSL Mars Hand Lens Imager",
    InstrumentRequirements {
        debayer: true,
        ilt: true,
        force_auto_subframe: false,
        apply_dct_coefficient_fix: false,
        auto_subframe: None,
        auto_subframe_determinate: auto_subframe_determinate!(|_instrument, width, height| {
            get_auto_subframing(width, height)
        }),
        use_subframe_determinate_if_no_subframe_rect: true,
        expected_subframing_determinate: expected_subframing_determinate!(
            |_instrument, width, height| { Ok(get_expected_subframing(width, height)) }
        ),

        ..Default::default()
    },
    Instrument::MslMAHLI
);

fn get_auto_subframing(width: usize, height: usize) -> AutoSubframe {
    if width == 1648 && height == 1200 {
        AutoSubframe {
            start_line: 16,
            start_sample: 48,
        }
    } else if width == 1632 && height == 1200 {
        AutoSubframe {
            start_line: 16,
            start_sample: 32,
        }
    } else {
        AutoSubframe {
            start_line: 3,
            start_sample: 3,
        }
    }
}

fn get_expected_subframing(width: usize, height: usize) -> SubframeDownsample {
    match (width, height) {
        (1648, 1200) => SubframeDownsample {
            subframe: Subframe {
                start_sample: 1,
                start_line: 1,
                width: 1648,
                height: 1200,
            },
            scale_factor: 1,
        },
        (1632, 1200) => SubframeDownsample {
            subframe: Subframe {
                start_sample: 1,
                start_line: 1,
                width: 1632,
                height: 1200,
            },
            scale_factor: 1,
        },
        (1584, 1184) => SubframeDownsample {
            subframe: Subframe {
                start_sample: 33,
                start_line: 17,
                width: 1584,
                height: 1184,
            },
            scale_factor: 1,
        },
        _ => {
            let sf = center_sensor_subframe(1648, 1200, width, height);
            SubframeDownsample {
                subframe: Subframe {
                    start_sample: sf.0,
                    start_line: sf.1,
                    width: sf.2,
                    height: sf.3,
                },
                scale_factor: 1,
            }
        }
    }
}
