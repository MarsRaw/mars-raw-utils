use crate::metadata::Subframe;

// first sample, first line, width, height, downsample
pub type SubframeTuple = (usize, usize, usize, usize, u32);

#[derive(Debug, Clone)]
pub struct SubframeDownsample {
    pub subframe: Subframe,
    pub scale_factor: u32,
}

impl SubframeDownsample {
    pub fn from_tuple(t: SubframeTuple) -> Self {
        SubframeDownsample {
            subframe: Subframe {
                start_sample: t.0,
                start_line: t.1,
                width: t.2,
                height: t.3,
            },
            scale_factor: t.4,
        }
    }
}

pub fn center_sensor_subframe(
    sensor_width: usize,
    sensor_height: usize,
    width: usize,
    height: usize,
) -> SubframeTuple {
    let start_sample = sensor_width / 2 - width / 2;
    let start_line = sensor_height / 2 - height / 2;
    (start_sample, start_line, width, height, 1)
}
