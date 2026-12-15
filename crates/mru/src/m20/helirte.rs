use crate::{
    calibrate::{Calibration, CompleteContext, cal_ok},
    calprofile::CalProfile,
    enums::Instrument,
    marsimage::MarsImage,
    register_calibrator,
};

use anyhow::Result;

#[derive(Copy, Clone)]
pub struct M20HeliRte {}

impl Calibration for M20HeliRte {
    fn accepts_instrument(&self, instrument: Instrument) -> bool {
        matches!(instrument, Instrument::M20HeliRte)
    }

    fn process_file(
        &self,
        raw_input: &MarsImage,
        cal_context: &CalProfile,
    ) -> Result<CompleteContext> {
        let mut raw = raw_input.to_owned();

        let data_max = 255.0;

        //if ! no_ilt {
        //    vprintln!("Decompanding...");
        //    raw.decompand().unwrap();
        //    data_max = decompanding::get_max_for_instrument(enums::Instrument::M20Watson) as f32;
        //}

        vprintln!("Flatfielding...");
        raw.flatfield();

        vprintln!("Applying color weights...");
        raw.apply_weight(
            cal_context.red_scalar,
            cal_context.green_scalar,
            cal_context.blue_scalar,
        );
        if cal_context.decorrelate_color {
            vprintln!("Normalizing with decorrelated colors...");
            raw.image.normalize_to_16bit_decorrelated();
        } else {
            vprintln!("Normalizing with correlated colors...");
            raw.image.normalize_to_16bit_with_max(data_max);
        }

        vprintln!("Writing to disk...");
        raw.update_history();

        cal_ok(cal_context, Some(raw))
    }
}

register_calibrator!("Mars2020 Ingenuity RTE Camera", M20HeliRte);
