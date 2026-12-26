use crate::{
    composite::{CompositeOptions, ExtentCont, ProjectionCont},
    enums::{Eye, Projection},
    marsimage::MarsImage,
    projection::mappingcanvas::{MapExtent, MappingCanvas},
};
use anyhow::{Error, Result, anyhow, bail};
use fast_math;
use sciimg::{
    camera::{
        cahvore::Cahvore,
        model::{ImageCoordinate, LookVector},
    },
    drawable::{Drawable, Point},
    image::{DownsampleImage, DownsampleScale, Image},
    quaternion::Quaternion,
    vector::Vector,
};
use std::f64::consts::{FRAC_PI_2, FRAC_PI_4, PI, TAU};

static SPHERE_RADIUS: f64 = 100.0;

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

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Default)]
pub enum CylMap {
    #[default]
    Equirectangular,
    Perspective,
    EqualArea,
    Mercator,
}

impl CylMap {
    pub fn project(&self, az: f64, el: f64) -> (f64, f64) {
        let el_c = el.clamp(-FRAC_PI_2 + 1e-6, FRAC_PI_2 - 1e-6);
        match self {
            CylMap::Equirectangular => (az, el),
            CylMap::Perspective => (az, el_c.tan()),
            CylMap::EqualArea => (az, el.sin()),
            CylMap::Mercator => (az, (FRAC_PI_4 + el_c / 2.0).tan().ln()),
        }
    }

    pub fn from_projection(projection: &Projection) -> Result<CylMap> {
        match projection {
            Projection::Equirectangular => Ok(CylMap::Equirectangular),
            Projection::EqualArea => Ok(CylMap::EqualArea),
            Projection::Perspective => Ok(CylMap::Perspective),
            Projection::Mercator => Ok(CylMap::Mercator),
            _ => Err(anyhow!("Invalid cylindrical projection")),
        }
    }
}

fn vector_to_cylindrical(v: &Vector, cyl_map: CylMap) -> AzEl {
    let (az, el) = cyl_map.project(
        fast_math::atan2(v.y as f32, v.x as f32) as f64,
        fast_math::atan2(v.z as f32, v.x.hypot(v.y) as f32) as f64,
    );

    AzEl {
        el: -el.wrap_pi().to_degrees(),
        az: az.wrap_tau().to_degrees(),
    }
}

fn lookvector_to_cylindrical(
    lv: &LookVector,
    quat: &Option<Quaternion>,
    origin_diff: &Vector,
    cyl_map: CylMap,
) -> AzEl {
    let ray = lv.intersect_to_sphere(SPHERE_RADIUS);
    let ray_moved = ray.subtract(origin_diff);
    let rotated = if let Some(quat) = quat {
        quat.rotate_vector(&ray_moved)
    } else {
        ray
    };
    vector_to_cylindrical(&rotated, cyl_map)
}

#[derive(Debug, Copy, Clone, PartialEq)]
pub struct CylindricalMapExtent {
    pub top_lat: f64,
    pub bottom_lat: f64,
    pub left_lon: f64,
    pub right_lon: f64,
    pub width: usize,
    pub height: usize,
    pub degrees_per_pixel: f64,
    pub cyl_map: CylMap,
}

impl MapExtent for CylindricalMapExtent {
    type Error = Error;

    fn create_new_from_files(
        options: &CompositeOptions,
        quat: &Option<Quaternion>,
    ) -> Result<Self, Self::Error>
    where
        Self: Sized,
    {
        CylindricalMapExtent::new_from_files(
            &options.in_files,
            quat,
            options.projection,
            options.downsample.unwrap_or_default(),
        )
    }
}

impl Default for CylindricalMapExtent {
    fn default() -> Self {
        CylindricalMapExtent {
            top_lat: f64::MIN,
            bottom_lat: f64::MAX,
            left_lon: f64::MAX,
            right_lon: f64::MIN,
            width: 0,
            height: 0,
            degrees_per_pixel: 0.0,
            cyl_map: CylMap::default(),
        }
    }
}

impl CylindricalMapExtent {
    pub fn union_azel(&mut self, other: &AzEl) {
        self.bottom_lat = self.bottom_lat.min(other.el);
        self.top_lat = self.top_lat.max(other.el);
        self.left_lon = self.left_lon.min(other.az);
        self.right_lon = self.right_lon.max(other.az);
    }

    pub fn union(&mut self, other: &CylindricalMapExtent) {
        self.bottom_lat = self.bottom_lat.min(other.bottom_lat);
        self.top_lat = self.top_lat.max(other.top_lat);
        self.left_lon = self.left_lon.min(other.left_lon);
        self.right_lon = self.right_lon.max(other.right_lon);
        self.degrees_per_pixel = self.degrees_per_pixel.max(other.degrees_per_pixel);
    }

    pub fn wrap_coord_extents(&mut self) {
        self.left_lon = self.left_lon.wrap_tau_degrees();
        self.right_lon = self.right_lon.wrap_tau_degrees();
    }

    pub fn dimensions_from_extents(&mut self) {
        self.height = ((self.top_lat - self.bottom_lat) / self.degrees_per_pixel).floor() as usize;
        self.width = ((self.right_lon - self.left_lon) / self.degrees_per_pixel).floor() as usize;
    }

    fn image_ls_to_az_el(
        model: &Cahvore,
        quat: &Option<Quaternion>,
        img_ls: &ImageCoordinate,
        cyl_map: CylMap,
    ) -> Option<AzEl> {
        match model.ls_to_look_vector(img_ls) {
            Ok(lv) => Some(lookvector_to_cylindrical(
                &lv,
                quat,
                &Vector::default(),
                cyl_map,
            )),
            Err(_) => None,
        }
    }

    fn determine_map_extent_for_image(
        img: &MarsImage,
        quat: &Option<Quaternion>,
        cyl_map: CylMap,
    ) -> Result<CylindricalMapExtent> {
        let mut context = CylindricalMapExtent::default();

        let scale_factor = img.get_scale_factor();

        let model = match img.get_cahvor() {
            Some(model) => model,
            None => bail!("Error: Invalid or missing camera model"),
        };

        let (x0, xh, x1) = (
            -0.5,
            (img.image.width as f64 / 2.0 - 0.5) * scale_factor as f64,
            (img.image.width as f64 - 0.5) * scale_factor as f64,
        );
        let (y0, yh, y1) = (
            -0.5,
            (img.image.height as f64 / 2.0 - 0.5) * scale_factor as f64,
            (img.image.height as f64 - 0.5) * scale_factor as f64,
        );

        // Here we check the four corners and the middle point of each four sides
        [
            (x0, y0),
            (x1, y0),
            (x0, y1),
            (x1, y1),
            (xh, y0),
            (xh, y1),
            (x0, yh),
            (x1, yh),
        ]
        .iter()
        .for_each(|(x, y)| {
            if let Some(azel) = CylindricalMapExtent::image_ls_to_az_el(
                &model,
                quat,
                &ImageCoordinate {
                    line: *y,
                    sample: *x,
                },
                cyl_map,
            ) {
                context.union_azel(&azel);
            }
        });

        let ang_horiz = model.pixel_angle_horiz().to_degrees();
        context.degrees_per_pixel = context.degrees_per_pixel.max(ang_horiz);

        Ok(context)
    }

    pub fn new_from_files(
        input_files: &[String],
        quat: &Option<Quaternion>,
        projection: ProjectionCont,
        downsample: DownsampleScale,
    ) -> Result<CylindricalMapExtent> {
        let mut extent = CylindricalMapExtent {
            cyl_map: match projection {
                ProjectionCont::Cylindrical(cyl_map) => cyl_map,
                _ => return Err(anyhow!("Unsupported projection type passed to cylindrical")),
            },
            ..Default::default()
        };

        input_files.iter().try_for_each(|input_file| {
            let mut img = match MarsImage::open(input_file) {
                Ok(img) => img,
                Err(why) => bail!("Failed to open file {}: {:?}", input_file, why),
            };

            if downsample != DownsampleScale::ScaleFactor1 {
                img.downsample(downsample)?;
            }

            let map_extent =
                CylindricalMapExtent::determine_map_extent_for_image(&img, quat, extent.cyl_map)?;
            extent.union(&map_extent);
            Ok(())
        })?;

        extent.wrap_coord_extents();
        extent.dimensions_from_extents();

        Ok(extent)
    }
}

#[derive(Debug)]
pub struct LatLon {
    pub lat: f64,
    pub lon: f64,
}

/////////////////////////////////
/////////////////////////////////

pub struct AzEl {
    pub az: f64,
    pub el: f64,
}

#[derive(Debug)]
pub struct MapCanvas {
    pub ctx: CylindricalMapExtent,
    pub quat: Option<Quaternion>,
    pub canvas: Image,
    pub anaglyph: bool,
}

impl MapCanvas {
    pub fn new(
        ctx: CylindricalMapExtent,
        quat: Option<Quaternion>,
        anaglyph: bool,
        mono: bool,
        transparent: bool,
    ) -> MapCanvas {
        // We cannot do both mono *and* anaglyph as anaglyph *requires* the multichannels for the
        // red/blue. So we will adopt the behavior that if the user wants mono and anaglyph, we will still
        // to the canvas in multichannel, but still convert the inputs to mono.
        let canvas = match (anaglyph, mono) {
            (false, true) => Image::create_mono_masked(ctx.width, ctx.height, !transparent),
            (_, _) => Image::create_masked(ctx.width, ctx.height, !transparent),
        };

        MapCanvas {
            ctx,
            quat,
            canvas,
            anaglyph,
        }
    }

    fn vector_at_az_el(az: f64, el: f64) -> Vector {
        Vector {
            x: el.cos() * az.cos(),
            y: el.cos() * az.sin(),
            z: -el.sin(),
        }
    }

    fn az_el_to_map_xy(&self, az_el: &AzEl) -> ImageCoordinate {
        let y = self.ctx.height as f64
            - ((az_el.el - self.ctx.bottom_lat) / (self.ctx.top_lat - self.ctx.bottom_lat)
                * self.ctx.height as f64);
        let x = (az_el.az - self.ctx.left_lon) / (self.ctx.right_lon - self.ctx.left_lon)
            * self.ctx.width as f64;
        ImageCoordinate { line: y, sample: x }
    }

    fn vector_to_cylindrical(&self, v: &Vector) -> AzEl {
        vector_to_cylindrical(v, self.ctx.cyl_map)
    }

    fn vector_to_map_xy(&self, v: &Vector) -> Option<ImageCoordinate> {
        // Images are rotated by `quat` before projection, so the vector must be too
        let rotated = match &self.quat {
            Some(quat) => quat.rotate_vector(v),
            None => v.to_owned(),
        };
        let mut ll = self.vector_to_cylindrical(&rotated);

        // lon is az in [0, 360); shift by a turn if the extent sits across the seam
        if ll.az < self.ctx.left_lon {
            ll.az += 360.0;
        } else if ll.az > self.ctx.right_lon {
            ll.az -= 360.0;
        }

        let map_xy = self.az_el_to_map_xy(&ll);
        let inside = map_xy.sample >= 0.0
            && map_xy.sample < self.ctx.width as f64
            && map_xy.line >= 0.0
            && map_xy.line < self.ctx.height as f64;
        inside.then_some(map_xy)
    }

    //////////////////////////////////
    //// Grids
    //////////////////////////////////

    fn draw_horizontal_gridline_at_elevation(&mut self, elevation: f64, data_value: f32) {
        let steps = self.ctx.width.max(1) * 2;

        for i in 0..steps {
            let az = i as f64 / steps as f64 * std::f64::consts::TAU;
            let v = MapCanvas::vector_at_az_el(az, elevation.to_radians());
            if let Some(ic) = self.vector_to_map_xy(&v) {
                for b in 0..self.canvas.bands.len() {
                    self.canvas.put(
                        ic.sample.floor() as usize,
                        ic.line.floor() as usize,
                        data_value,
                        b,
                    );
                }
            }
        }
    }

    fn draw_vertical_gridline_at_azimuth(&mut self, azimuth: f64, data_value: f32) {
        let steps = self.ctx.height.max(1) * 2;

        for i in 0..steps {
            let el = i as f64 / steps as f64 * std::f64::consts::PI - std::f64::consts::PI / 2.0;
            let v = MapCanvas::vector_at_az_el(azimuth.to_radians(), el);
            if let Some(ic) = self.vector_to_map_xy(&v) {
                for b in 0..self.canvas.bands.len() {
                    self.canvas.put(
                        ic.sample.floor() as usize,
                        ic.line.floor() as usize,
                        data_value,
                        b,
                    );
                }
            }
        }
    }
}

impl MappingCanvas for MapCanvas {
    fn anaglyph(&self) -> bool {
        self.anaglyph
    }

    fn mono(&self) -> bool {
        self.canvas.num_bands() == 1
    }

    fn draw_grid(&mut self, data_value: f32, azimuth_step: usize, elevation_step: usize) {
        let grid_bottom = ((self.ctx.bottom_lat / 10.0).floor() * 10.0) as i32;
        let grid_top = ((self.ctx.top_lat / 10.0).ceil() * 10.0) as i32;

        let grid_left = ((self.ctx.left_lon / 10.0).floor() * 10.0) as i32;
        let grid_right = ((self.ctx.right_lon / 10.0).ceil() * 10.0) as i32;

        for el in (grid_bottom..=grid_top).step_by(elevation_step) {
            self.draw_horizontal_gridline_at_elevation(el as f64, data_value);
        }

        for az in (grid_left..=grid_right).step_by(azimuth_step) {
            self.draw_vertical_gridline_at_azimuth(az as f64, data_value);
        }
    }

    fn paint_tri(&mut self, p0: &Point, p1: &Point, p2: &Point, avg_pixels: bool, eye: Eye) {
        self.canvas
            .paint_tri_with_channel_rule(p0, p1, p2, avg_pixels, |c| {
                (c == 0 && matches!(eye, Eye::Left | Eye::DontCare))
                    || ((c == 1 || c == 2) && matches!(eye, Eye::Right | Eye::DontCare))
            });
    }

    fn image_ls_to_map_xy(
        &self,
        model: &Cahvore,
        img_ls: &ImageCoordinate,
        origin_diff: &Vector,
    ) -> Result<Option<ImageCoordinate>> {
        let lv = match model.ls_to_look_vector(img_ls) {
            Ok(lv) => lv,
            Err(_) => return Ok(None),
        };
        let azel = lookvector_to_cylindrical(&lv, &self.quat, origin_diff, self.ctx.cyl_map);
        Ok(Some(self.az_el_to_map_xy(&azel)))
    }

    fn final_image(&self) -> Image {
        self.canvas.to_owned()
    }
}

pub fn create_map_extent(
    options: &CompositeOptions,
    quat: &Option<Quaternion>,
) -> Result<CylindricalMapExtent, Error> {
    if let Some(map_extent) = &options.map_extent {
        match map_extent {
            ExtentCont::Cylindrical(map_extent) => Ok(map_extent.to_owned()),
            ExtentCont::Polar(_) => {
                Err(anyhow!("Unsupported map extent type passed to cylindrical"))
            }
        }
    } else {
        CylindricalMapExtent::create_new_from_files(options, quat)
    }
}

pub fn create_map_canvas(
    options: &CompositeOptions,
    quat: &Option<Quaternion>,
    extent: &CylindricalMapExtent,
) -> MapCanvas {
    MapCanvas::new(
        extent.to_owned(),
        quat.to_owned(),
        options.anaglyph,
        options.mono,
        options.transparent,
    )
}
