pub use crate::anaglyph;
pub use crate::calibrate::*;
pub use crate::calprofile::CalProfile;
pub use crate::constants;
pub use crate::decorr;
pub use crate::enums::*;
pub use crate::linearize;
pub use crate::m20;
pub use crate::m20::fetch::M20Fetch;
pub use crate::marsimage::MarsImage;
pub use crate::max;
pub use crate::mer;
pub use crate::metadata;
pub use crate::min;
pub use crate::msl;
pub use crate::nsyt;
pub use crate::psyche;
pub use crate::psyche::fetch::PsycheFetch;
pub use crate::remotequery;
pub use crate::remotequery::FetchError;
pub use crate::time;
pub use crate::util;

use std::f64::consts::{PI, TAU};

pub use stump::{
    format_complete, format_done, format_fail, format_warn, print_complete, print_done, print_fail,
    print_warn,
};

use backtrace::Backtrace;
use std::panic;

pub fn init_panic_handler() {
    panic::set_hook(Box::new(|_info| {
        if stump::is_verbose() {
            println!("{:?}", Backtrace::new());
        }
    }));
}

// Wrap elevation/azimuth, latitude/longitude into 0-90, 0-360 deg
pub trait WrapCylindrical<T> {
    fn wrap_pi(&self) -> T;
    fn wrap_pi_degrees(&self) -> T;
    fn wrap_tau(&self) -> T;
    fn wrap_tau_degrees(&self) -> T;
}

impl WrapCylindrical<f64> for f64 {
    fn wrap_pi(&self) -> f64 {
        (self + PI).rem_euclid(TAU) - PI
    }
    fn wrap_pi_degrees(&self) -> f64 {
        self.to_radians().wrap_pi().to_degrees()
    }

    fn wrap_tau(&self) -> f64 {
        (self + TAU).rem_euclid(TAU * 2.0) - TAU
    }

    fn wrap_tau_degrees(&self) -> f64 {
        self.to_radians().wrap_tau().to_degrees()
    }
}
