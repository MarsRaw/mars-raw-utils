use crate::{
    enums::Projection,
    projection::{
        self,
        cylindrical::{self, CylMap, CylindricalMapExtent},
        polar::{self, PolarMapExtent, PolarView, RadialMap},
    },
};
use anyhow::Result;
use sciimg::{
    image::{DownsampleScale, Image},
    quaternion::Quaternion,
    vector::Vector,
};

#[derive(Debug, Clone, Copy)]
pub enum ProjectionCont {
    Polar(RadialMap),
    Cylindrical(CylMap),
}

impl ProjectionCont {
    pub fn from_projection(projection: Projection) -> ProjectionCont {
        match projection {
            Projection::Equirectangular => Self::Cylindrical(CylMap::Equirectangular),
            Projection::Perspective => Self::Cylindrical(CylMap::Perspective),
            Projection::EqualArea => Self::Cylindrical(CylMap::EqualArea),
            Projection::Mercator => Self::Cylindrical(CylMap::Mercator),
            Projection::PolarEquidistant => Self::Polar(RadialMap::Equidistant),
            Projection::PolarStereographic => Self::Polar(RadialMap::Stereographic),
            Projection::PolarEqualArea => Self::Polar(RadialMap::EqualArea),
            Projection::PolarOrthographic => Self::Polar(RadialMap::Orthographic),
            Projection::PolarRectilinear => Self::Polar(RadialMap::Rectilinear),
        }
    }
}

#[derive(Debug, Clone, Copy)]
pub enum ExtentCont {
    Polar(PolarMapExtent),
    Cylindrical(CylindricalMapExtent),
}

impl ExtentCont {
    pub fn determine_from_files(options: &CompositeOptions) -> Result<ExtentCont> {
        let quat = Quaternion::from_pitch_roll_yaw(0.0, 0.0, options.azimuth_rotation.to_radians());

        match options.projection {
            ProjectionCont::Cylindrical(_) => Ok(ExtentCont::Cylindrical(
                cylindrical::create_map_extent(options, &Some(quat))?,
            )),
            ProjectionCont::Polar(_) => Ok(ExtentCont::Polar(polar::create_map_extent(
                options,
                &Some(quat),
            )?)),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompositeOptions {
    pub in_files: Vec<String>,
    pub anaglyph: bool,
    pub azimuth_rotation: f64,
    pub max_edge_length_polar: usize,
    pub polar_view: PolarView,
    pub projection: ProjectionCont,
    pub draw_grid: bool,
    pub grid_data_value: f32,
    pub grid_azimuth_step: usize,
    pub grid_elevation_step: usize,
    pub transparent: bool,
    pub initial_origin: Option<Vector>,
    pub map_extent: Option<ExtentCont>,
    pub mono: bool,
    pub downsample: Option<DownsampleScale>,
}

impl Default for CompositeOptions {
    fn default() -> Self {
        Self {
            in_files: Default::default(),
            anaglyph: Default::default(),
            azimuth_rotation: Default::default(),
            max_edge_length_polar: Default::default(),
            polar_view: Default::default(),
            projection: ProjectionCont::Cylindrical(CylMap::Equirectangular),
            draw_grid: Default::default(),
            grid_data_value: 65535.0,
            grid_azimuth_step: 10,
            grid_elevation_step: 10,
            transparent: Default::default(),
            initial_origin: Default::default(),
            map_extent: None,
            mono: false,
            downsample: None,
        }
    }
}

pub fn create_composite(options: &CompositeOptions) -> Result<Image> {
    projection::mappingcanvas::create_composite(options)
}
