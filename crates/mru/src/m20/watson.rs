use crate::{
    auto_subframe_determinate, basic_calibrator,
    calibrate::{AutoSubframe, InstrumentRequirements},
    enums::Instrument,
};

basic_calibrator!(
    "Mars2020 Watson",
    InstrumentRequirements {
        debayer: true,
        ilt: true,

        apply_dct_coefficient_fix: false,
        dark_signal_correction: true,
        dsc_required_pixel_width: 1648,
        dark_reference_column_width: 15,

        force_auto_subframe: true,
        auto_subframe: None,
        auto_subframe_determinate: auto_subframe_determinate!(|_, width, _| {
            if width == 1648 {
                AutoSubframe {
                    start_line: 4,
                    start_sample: 24,
                }
            } else {
                AutoSubframe {
                    start_line: 1,
                    start_sample: 1,
                }
            }
        }),
        ..Default::default()
    },
    Instrument::M20Watson,
);
