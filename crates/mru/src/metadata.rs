use crate::enums::{Instrument, Mission, Projection, VerticalPerspective};
use crate::serializers::{
    as_tuple, as_utc_datetime, as_utc_datetime_opt, default_blank, default_false,
    default_vec_f64_none,
};

use chrono::{DateTime, Utc};
use sciimg::camera::cahvore::Cahvore;
use sciimg::quaternion::Quaternion;
use sciimg::vector::Vector;
use serde::{Deserialize, Serialize};

use anyhow::{Result, anyhow};
use std::env;
use std::fs::File;
use std::io::Read;
use std::path::Path;
use std::str::FromStr;

#[derive(Serialize, Deserialize, Clone, Default, Debug, PartialEq)]
pub struct Subframe {
    // Weirdly, start_sample & start_line are 1 based
    pub start_sample: usize,
    pub start_line: usize,
    pub width: usize,
    pub height: usize,
}

impl Subframe {
    pub fn from_vec(v: &[usize]) -> Self {
        Subframe {
            start_sample: v[0],
            start_line: v[1],
            width: v[2],
            height: v[3],
        }
    }

    pub fn from_vec_f64(v: &[f64]) -> Self {
        Subframe {
            start_sample: v[0] as usize,
            start_line: v[1] as usize,
            width: v[2] as usize,
            height: v[3] as usize,
        }
    }

    pub fn to_vec(&self) -> Vec<usize> {
        vec![self.start_sample, self.start_line, self.width, self.height]
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct HistoryEntry {
    command: String,
    #[serde(with = "as_utc_datetime")]
    date: DateTime<Utc>,
    software_name: String,
    software_version: String,
}

impl HistoryEntry {
    pub fn now() -> Self {
        HistoryEntry {
            command: env::args().collect::<Vec<String>>().join(" "),
            date: Utc::now(),
            software_name: env!("CARGO_PKG_NAME").to_string(),
            software_version: env!("CARGO_PKG_VERSION").to_string(),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct ProcessingState {
    #[serde(default = "default_false")]
    pub decompand: bool,
    #[serde(default = "default_false")]
    pub debayer: bool,
    #[serde(default = "default_false")]
    pub flatfield: bool,
    #[serde(default = "default_false")]
    pub radiometric: bool,
    #[serde(default = "default_false")]
    pub inpaint: bool,
    #[serde(default = "default_false")]
    pub cropped: bool,
    #[serde(default = "default_false")]
    pub linearized: bool,
    pub history: Vec<HistoryEntry>,
}

impl ProcessingState {
    pub fn update_history(&mut self) {
        self.history.push(HistoryEntry::now());
    }
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct ImageMetadata {
    pub link: String,
    pub credit: String,
    pub imageid: String,
    pub caption: String,
    #[serde(with = "as_utc_datetime")]
    pub date_taken_utc: DateTime<Utc>,
    #[serde(with = "as_utc_datetime")]
    pub date_received: DateTime<Utc>,
    #[serde(default = "default_blank")]
    pub remote_image_url: String,
    #[serde(with = "as_utc_datetime_opt")]
    pub created_at: Option<DateTime<Utc>>,
    #[serde(with = "as_utc_datetime_opt")]
    pub updated_at: Option<DateTime<Utc>>,
    pub derived_filename: String,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct SurfaceMetadata {
    pub sol: u32,

    pub date_taken_mars: Option<String>,

    pub subframe_rect: Option<Subframe>,
    pub scale_factor: u32,
    pub instrument: String,
    pub filter_name: Option<String>,
    pub camera_vector: Option<Vector>,
    pub mast_az: Option<f64>,
    pub mast_el: Option<f64>,
    pub sclk: Option<f64>,

    pub focal_length: Option<f32>,
    pub focus_mechanism_motor_count: Option<u16>,

    #[serde(default = "default_false")]
    pub thumbnail: bool,

    #[serde(default = "default_blank")]
    pub sample_type: String,

    #[serde(with = "as_tuple", default = "default_vec_f64_none")]
    pub dimension: Option<Vec<f64>>,

    pub camera_position: Option<Vector>,

    pub xyz: Option<Vector>,

    pub camera_model_type: Option<String>,
    pub site: Option<u32>,
    pub drive: Option<u32>,

    pub camera_model_component_list: Cahvore,

    pub attitude: Option<Quaternion>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct FlightMetadata {
    pub id: u32,
    pub width: u32,
    pub height: u32,
    pub instrument: String,
    pub camera_name: String,
    pub camera_title: String,
    pub filter: u32,
    pub filter_name: String,
    pub filter_wavelength: String,
    pub target: Option<String>,
    pub distance: Option<u32>,
    pub orbit_number: Option<u32>,
    pub spacecraft_clock: Option<f64>,
    pub subframe_rect: Option<Subframe>,
}

#[derive(Serialize, Deserialize, Clone)]
#[allow(clippy::large_enum_variant)]
pub enum MissionMetadata {
    Surface(SurfaceMetadata),
    Flight(FlightMetadata),
}

impl Default for MissionMetadata {
    fn default() -> Self {
        MissionMetadata::Surface(SurfaceMetadata::default())
    }
}

// A metadata representative of enums::VerticalPerspective
#[derive(Debug, Copy, Clone, PartialEq, Eq, Serialize, Deserialize, Default)]
pub enum Perspective {
    Sky,
    #[default]
    Ground,
    GroundAngle,
}

impl Perspective {
    pub fn from_vertical_perspective(vert_perspective: VerticalPerspective) -> Self {
        match vert_perspective {
            VerticalPerspective::Ground => Perspective::Ground,
            VerticalPerspective::GroundAngle => Perspective::GroundAngle,
            VerticalPerspective::Sky => Perspective::Sky,
        }
    }

    pub fn to_vertical_perspective(&self) -> VerticalPerspective {
        match self {
            Self::Ground => VerticalPerspective::Ground,
            Self::GroundAngle => VerticalPerspective::GroundAngle,
            Self::Sky => VerticalPerspective::Sky,
        }
    }
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, Default)]
pub struct CylindricalProjectionParameters {
    pub top_lat: f64,
    pub bottom_lat: f64,
    pub left_lon: f64,
    pub right_lon: f64,
    pub width: usize,
    pub height: usize,
    pub degrees_per_pixel: f64,
    pub gridlines: bool,
    pub grid_azimuth_step: usize,
    pub grid_elevation_step: usize,
    pub grid_data_value: f32,
    pub transparent: bool,
    pub azimuth_rotation: f64,
    pub vertical_perspective: Perspective,
    pub mono: bool,
    pub downsample: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, Default)]
pub enum Pole {
    #[default]
    Zenith,
    Nadir,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy, Default)]
pub struct PolarProjectionParameters {
    pub min_x: f64,
    pub max_x: f64,
    pub min_y: f64,
    pub max_y: f64,
    pub max_radius: f64,
    pub max_edge_length: usize,
    pub eye_height: f64,
    pub pole: Pole,
    pub max_theta: f64,
    pub gridlines: bool,
    pub grid_azimuth_step: usize,
    pub grid_elevation_step: usize,
    pub grid_data_value: f32,
    pub transparent: bool,
    pub azimuth_rotation: f64,
    pub vertical_perspective: Perspective,
    pub mono: bool,
    pub downsample: Option<usize>,
}

#[derive(Debug, Serialize, Deserialize, Clone, Copy)]
pub enum ProjectionParameters {
    Cylindrical(CylindricalProjectionParameters),
    Polar(PolarProjectionParameters),
}

impl Default for ProjectionParameters {
    fn default() -> Self {
        ProjectionParameters::Cylindrical(CylindricalProjectionParameters::default())
    }
}

#[derive(Debug, Serialize, Deserialize, Default, Clone, Copy)]
pub struct ImageProjection {
    pub projection: Projection,
    pub parameters: ProjectionParameters,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct MosaicInput {
    pub file: String,

    // Gain will be used for luminance matching when assembling the mosaic
    pub gain: f64,
}

#[derive(Debug, Serialize, Deserialize, Default, Clone)]
pub struct Mosaic {
    pub projection: ImageProjection,

    // Input files
    pub sources: Vec<MosaicInput>,
}

#[derive(Serialize, Deserialize, Clone, Default)]
pub struct Metadata {
    pub flight_mission: Mission,
    pub processing: ProcessingState,
    pub image: ImageMetadata,
    pub mission: MissionMetadata,
    pub mosaic: Option<Mosaic>,
}

impl Metadata {
    pub fn imageid(&self) -> &str {
        &self.image.imageid
    }

    pub fn instrument_string(&self) -> String {
        match &self.mission {
            MissionMetadata::Surface(m) => m.instrument.clone(),
            MissionMetadata::Flight(m) => m.instrument.clone(),
        }
    }

    pub fn instrument(&self) -> Result<Instrument> {
        match Instrument::from_str(&self.instrument_string()) {
            Ok(ins) => Ok(ins),
            Err(why) => Err(anyhow!("Error parsing instrument string: {:?}", why)),
        }
    }

    pub fn from_surface(&mut self, rover_metadata: &SurfaceMetadata) {
        self.mission = MissionMetadata::Surface(rover_metadata.clone())
    }

    pub fn from_flight(&mut self, psyche_metadata: &FlightMetadata) {
        self.mission = MissionMetadata::Flight(psyche_metadata.clone())
    }

    pub fn as_surface(&self) -> Option<&SurfaceMetadata> {
        if let MissionMetadata::Surface(m) = &self.mission {
            Some(m)
        } else {
            None
        }
    }

    pub fn as_flight(&self) -> Option<&FlightMetadata> {
        if let MissionMetadata::Flight(m) = &self.mission {
            Some(m)
        } else {
            None
        }
    }
}

pub trait MetadataConvert {
    fn to_mru_metadata(&self) -> Metadata;
}

pub fn load_image_metadata<P: AsRef<Path>>(json_path: P) -> Result<Metadata> {
    let mut file = match File::open(json_path) {
        Err(why) => panic!("couldn't open {}", why),
        Ok(file) => file,
    };

    let mut buf: Vec<u8> = Vec::default();
    file.read_to_end(&mut buf).unwrap();
    let json = String::from_utf8(buf).unwrap();

    let metadata = serde_json::from_str(&json).unwrap();

    Ok(metadata)
}
