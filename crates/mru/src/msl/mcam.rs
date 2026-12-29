use crate::{
    auto_subframe_determinate, basic_calibrator,
    calibration::calibrate::{AutoSubframe, InstrumentRequirements},
    enums::Instrument,
    expected_subframing_determinate,
    subframing::{SubframeDownsample, SubframeTuple, center_sensor_subframe},
};

use anyhow::{Result, anyhow};

basic_calibrator!(
    "MSL MastCam",
    InstrumentRequirements {
        debayer: true,
        ilt: true,
        force_auto_subframe: true,
        apply_dct_coefficient_fix: true,
        auto_subframe: None,
        auto_subframe_determinate: auto_subframe_determinate!(|instrument, width, height| {
            get_auto_subframing(instrument, width, height)
        }),
        use_subframe_determinate_if_no_subframe_rect: true,
        expected_subframing_determinate: expected_subframing_determinate!(
            |instrument, width, height| { get_expected_subframing(instrument, width, height) }
        ),

        ..Default::default()
    },
    Instrument::MslMastcamLeft,
    Instrument::MslMastcamRight
);

fn get_expected_subframing_mast_left(width: usize, height: usize) -> SubframeTuple {
    match (width, height) {
        (1648, 1200) => (1, 1, 1648, 1200, 1),
        (1600, 1200) => (33, 1, 1600, 1200, 1),
        (1328, 1184) => (161, 17, 1328, 1184, 1),
        (1152, 1536) => (17, 17, 1152, 1536, 1),
        (1152, 432) => (305, 385, 1152, 432, 1),
        (752, 432) => (97, 385, 752, 432, 1),
        (672, 896) => (113, 49, 672, 896, 1),
        (512, 512) => (545, 321, 512, 512, 1),
        (384, 320) => (625, 721, 384, 320, 1),
        (128, 1200) => (577, 1, 128, 1200, 1),
        (128, 128) => (641, 545, 128, 128, 1),
        (80, 112) => (113, 49, 80, 112, 8),
        _ => center_sensor_subframe(1648, 1200, width, height),
    }
}

fn get_expected_subframing_mast_right(width: usize, height: usize) -> SubframeTuple {
    match (width, height) {
        (1648, 1200) => (1, 1, 1648, 1200, 1),
        (1600, 1200) => (33, 1, 1600, 1200, 1),
        (1536, 1152) => (17, 17, 1536, 1152, 1),
        (1328, 1184) => (161, 17, 1328, 1184, 1),
        (1152, 944) => (305, 33, 1152, 944, 1),
        (848, 848) => (401, 193, 848, 848, 1),
        (128, 128) => (769, 545, 128, 128, 1),
        _ => center_sensor_subframe(1648, 1200, width, height),
    }
}

fn get_expected_subframing(
    instrument: Instrument,
    width: usize,
    height: usize,
) -> Result<SubframeDownsample> {
    match instrument {
        Instrument::MslMastcamLeft => Ok(SubframeDownsample::from_tuple(
            get_expected_subframing_mast_left(width, height),
        )),
        Instrument::MslMastcamRight => Ok(SubframeDownsample::from_tuple(
            get_expected_subframing_mast_right(width, height),
        )),
        _ => Err(anyhow!("Not a MastCam instrument")),
    }
}

fn get_auto_subframing(_: Instrument, width: usize, height: usize) -> AutoSubframe {
    if width == 1536 {
        AutoSubframe {
            start_line: 0,
            start_sample: 161,
        }
    } else if (width == 1600 && height == 1200) || (width == 1648 && height == 1200) {
        AutoSubframe {
            start_line: 13,
            start_sample: 125,
        }
    } else {
        AutoSubframe {
            start_line: 3,
            start_sample: 3,
        }
    }
}
