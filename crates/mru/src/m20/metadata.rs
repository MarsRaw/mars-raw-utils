use crate::enums::Mission;
use crate::metadata::MissionMetadata::Surface;
use crate::metadata::Subframe;
use crate::serializers::{as_cahvore, as_quaternion, as_tuple, as_utc_datetime};
use crate::{
    constants,
    metadata::{ImageMetadata, Metadata, MetadataConvert, ProcessingState, SurfaceMetadata},
};
use anyhow::Result;
use anyhow::anyhow;
use chrono::{DateTime, Utc};
use sciimg::prelude::*;
use sciimg::quaternion::Quaternion;
use sciimg::vector::Vector;
use serde::{Deserialize, Serialize};
use std::fs::File;
use std::io::Read;

#[derive(Serialize, Deserialize, Debug, Clone)]
pub struct Extended {
    #[serde(alias = "mastAz")]
    pub mast_az: String,

    #[serde(alias = "mastEl")]
    pub mast_el: String,
    pub sclk: String,

    #[serde(alias = "scaleFactor")]
    pub scale_factor: String,

    #[serde(with = "as_tuple")]
    pub xyz: Option<Vec<f64>>,

    #[serde(alias = "subframeRect")]
    #[serde(with = "as_tuple")]
    pub subframe_rect: Option<Vec<f64>>,

    #[serde(with = "as_tuple")]
    pub dimension: Option<Vec<f64>>,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ImageFiles {
    pub medium: String,
    pub small: String,
    pub full_res: String,
    pub large: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct Camera {
    pub filter_name: String,

    #[serde(with = "as_tuple")]
    pub camera_vector: Option<Vec<f64>>,

    #[serde(with = "as_cahvore")]
    pub camera_model_component_list: Cahvore,

    #[serde(with = "as_tuple")]
    pub camera_position: Option<Vec<f64>>,
    pub instrument: String,
    pub camera_model_type: String,
}

#[derive(Serialize, Deserialize, Clone)]
pub struct ImageRecord {
    pub extended: Extended,
    pub sol: u32,

    #[serde(with = "as_quaternion")]
    pub attitude: Option<Quaternion>,
    pub image_files: ImageFiles,
    pub imageid: String,
    pub camera: Camera,
    pub caption: String,
    pub sample_type: String,
    pub date_taken_mars: String,
    pub credit: String,

    #[serde(with = "as_utc_datetime")]
    pub date_taken_utc: DateTime<Utc>,
    pub json_link: String,
    pub link: String,
    pub drive: String,
    pub title: String,
    pub site: u32,

    #[serde(with = "as_utc_datetime")]
    pub date_received: DateTime<Utc>,
}

#[derive(Serialize, Deserialize)]
pub struct M20ApiResults {
    pub images: Vec<ImageRecord>,
    pub per_page: String,
    pub total_results: u32,

    // Skip this for now. Some times this is encoded as a number, other times it's a string
    #[serde(skip_deserializing)]
    pub page: u32,
    pub mission: String,
    pub total_images: u32,
}

impl MetadataConvert for ImageRecord {
    fn to_mru_metadata(&self) -> Metadata {
        Metadata {
            flight_mission: Mission::Mars2020,
            processing: ProcessingState::default(),
            image: ImageMetadata {
                link: self.link.clone(),
                credit: self.credit.clone(),
                imageid: self.imageid.clone(),
                caption: "".to_owned(),
                date_taken_utc: self.date_taken_utc,
                date_received: self.date_received,
                remote_image_url: self.image_files.full_res.clone(),
                created_at: None,
                updated_at: None,
                derived_filename: path::basename(self.image_files.full_res.as_str()),
            },
            mission: Surface(SurfaceMetadata {
                sol: self.sol,
                date_taken_mars: Some(self.date_taken_mars.clone()),
                subframe_rect: self
                    .extended
                    .subframe_rect
                    .as_ref()
                    .map(|v| Subframe::from_vec_f64(v)),
                scale_factor: if self.extended.scale_factor == "UNK" {
                    1
                } else {
                    self.extended.scale_factor.parse::<u32>().unwrap_or(1)
                },
                instrument: self.camera.instrument.clone(),
                filter_name: None,
                // camera_vector: Some(Vector::from_vec(&self.camera.camera_vector).unwrap()),
                camera_vector: self
                    .camera
                    .camera_vector
                    .clone()
                    .map(|cv| Vector::from_vec(&cv).unwrap()),
                mast_az: None,
                mast_el: None,
                sclk: self.extended.sclk.parse::<f64>().ok(),
                thumbnail: self.sample_type == "Thumbnail",
                sample_type: String::new(),
                dimension: None,
                camera_position: self
                    .camera
                    .camera_position
                    .clone()
                    .map(|cp| Vector::from_vec(&cp).unwrap()),
                xyz: self
                    .extended
                    .xyz
                    .clone()
                    .map(|c| Vector::from_vec(&c).unwrap()),
                camera_model_type: Some(self.camera.camera_model_type.clone()),
                site: Some(self.site),
                drive: self.drive.parse::<u32>().ok(),
                camera_model_component_list: self.camera.camera_model_component_list.clone(),
                attitude: self.attitude,
            }),
            mosaic: None,
        }
    }
}

/*
impl ImageMetadata for ImageRecord {
    fn get_date_received(&self) -> DateTime<Utc> {
        self.date_received
    }

    fn get_xyz(&self) -> Option<Vec<f64>> {
        self.extended.xyz.as_ref().cloned()
    }

    fn get_dimension(&self) -> Option<Vec<f64>> {
        self.extended.dimension.as_ref().cloned()
    }

    fn get_sample_type(&self) -> String {
        self.sample_type.clone()
    }

    fn get_link(&self) -> String {
        self.image_files.full_res.clone()
    }

    fn get_credit(&self) -> String {
        self.credit.clone()
    }

    fn get_sol(&self) -> u32 {
        self.sol
    }

    fn get_imageid(&self) -> String {
        self.imageid.clone()
    }

    fn get_caption(&self) -> String {
        self.caption.clone()
    }

    fn get_date_taken_utc(&self) -> DateTime<Utc> {
        self.date_taken_utc
    }

    fn get_date_taken_mars(&self) -> Option<String> {
        Some(self.date_taken_mars.clone())
    }

    fn get_subframe_rect(&self) -> Option<Vec<f64>> {
        self.extended.subframe_rect.as_ref().cloned()
    }

    fn get_scale_factor(&self) -> u32 {
        if self.extended.scale_factor == "UNK" {
            return 1;
        }

        let sf = self.extended.scale_factor.parse::<u32>();
        sf.unwrap_or(1)
    }

    fn get_instrument(&self) -> String {
        self.camera.instrument.clone()
    }

    fn get_filter_name(&self) -> Option<String> {
        Some(self.camera.filter_name.clone())
    }

    fn get_camera_vector(&self) -> Option<Vec<f64>> {
        self.camera.camera_vector.clone()
    }

    fn get_camera_model_component_list(&self) -> Cahvore {
        self.camera.camera_model_component_list.clone()
    }

    fn get_camera_position(&self) -> Option<Vec<f64>> {
        self.camera.camera_position.clone()
    }

    fn get_camera_model_type(&self) -> Option<String> {
        Some(self.camera.camera_model_type.clone())
    }

    fn get_site(&self) -> Option<u32> {
        Some(self.site)
    }

    fn get_drive(&self) -> Option<u32> {
        self.drive.parse::<u32>().ok()
    }

    fn get_mast_az(&self) -> Option<f64> {
        self.extended.mast_az.parse::<f64>().ok()
    }

    fn get_mast_el(&self) -> Option<f64> {
        self.extended.mast_el.parse::<f64>().ok()
    }

    fn get_sclk(&self) -> Option<f64> {
        self.extended.sclk.parse::<f64>().ok()
    }

    fn is_thumbnail(&self) -> bool {
        self.sample_type == "Thumbnail"
    }

    fn get_remote_image_url(&self) -> String {
        self.image_files.full_res.clone()
    }

    fn get_attitude(&self) -> Option<Quaternion> {
        self.attitude
    }
}
     */

pub fn load_metadata_file(file_path: String) -> Result<Metadata> {
    vprintln!("Loading metadata file from {}", file_path);

    if !path::file_exists(file_path.as_str()) {
        return Err(anyhow!(constants::status::FILE_NOT_FOUND));
    }

    let mut file = match File::open(&file_path) {
        Err(why) => panic!("couldn't open {}", why),
        Ok(file) => file,
    };

    let mut buf: Vec<u8> = Vec::default();
    file.read_to_end(&mut buf).unwrap();
    let s = String::from_utf8(buf).unwrap();

    let res: ImageRecord = serde_json::from_str(s.as_str()).unwrap();

    Ok(res.to_mru_metadata())
}
