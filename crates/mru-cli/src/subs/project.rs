use crate::subs::runnable::RunnableSubcommand;
use anyhow::Result;
use anyhow::anyhow;
use clap::Parser;
use mru::composite::CompositeOptions;
use mru::composite::ExtentCont;
use mru::composite::ProjectionCont;
use mru::composite::create_composite;
use mru::enums::Projection;
use mru::enums::VerticalPerspective;
use mru::marsimage::MarsImage;
use mru::metadata;
use mru::metadata::CylindricalProjectionParameters;
use mru::metadata::Perspective;
use mru::metadata::PolarProjectionParameters;
use mru::metadata::ProjectionParameters;
use mru::metadata::{ImageProjection, Mosaic, MosaicInput};
use mru::projection::cylindrical;
use mru::projection::polar;
use mru::projection::polar::PolarView;
use mru::projection::polar::Pole;
use mru::util;
use rayon::iter::IntoParallelRefIterator as _;
use rayon::iter::ParallelIterator;
use sciimg::camera::model::ImageCoordinate;
use sciimg::image::DownsampleScale;
use sciimg::image::SaveImage;
use sciimg::path::PathToStringExt;
use sciimg::vector::Vector;
use stump;

pb_create_spinner!();

#[derive(Parser)]
#[command(author, version, about = "Create cylindrical projection of an input image", long_about = None)]
pub struct Project {
    #[arg(long, short, help = "Input images", num_args = 1..)]
    input_files: Vec<std::path::PathBuf>,

    #[arg(long, short = 't', help = "Transparent background")]
    transparent: bool,

    #[arg(
        long,
        short = 'r',
        help = "Azimuth rotation",
        allow_negative_numbers = true
    )]
    azimuth: Option<f64>,

    #[arg(
        long,
        short = 's',
        help = "Image size used as length & height for polar projections (default: 2048)"
    )]
    size: Option<usize>,

    #[arg(
        long,
        short = 'd',
        help = "Maximum distance (meters) for polar projections (default: 25.0)"
    )]
    distance: Option<f64>,

    #[arg(
        long,
        short = 'P',
        help = "Vertical perspective (ground, sky) for polar projections (default: ground)"
    )]
    perspective: Option<VerticalPerspective>,

    #[arg(
        long,
        short = 'p',
        help = "Mosaic projection (default: equirectangular)"
    )]
    projection: Option<Projection>,

    #[arg(
        long,
        short = 'e',
        help = "Override eye height (meters) for polar projections"
    )]
    eye_height: Option<f64>,

    #[arg(
        long,
        short = 'z',
        help = "Maximum angle from center (zenith or nadir) (default: 90/deg)"
    )]
    max_zenith_angle: Option<f64>,

    #[arg(long, short = 'm', help = "Render in monochrome")]
    mono: bool,

    #[arg(
        long,
        short = 'D',
        help = "Downsample scale. 1 or a power of 2 from 2-8 "
    )]
    downsample: Option<usize>,
}

fn mast_azimuth_from_metadata(image: &MarsImage) -> Result<f64> {
    let metadata = match image.metadata.as_surface() {
        Some(md) => md,
        None => return Err(anyhow!("Error: Insufficient or missing image metadata")),
    };

    let cv = match &metadata.camera_vector {
        Some(cv) => cv.to_owned(),
        None => Vector::default(),
    }
    .normalized();

    Ok(cv.y.atan2(cv.x).rem_euclid(std::f64::consts::TAU))
}

fn mast_azimuth_from_camera_model(image: &MarsImage) -> Result<f64> {
    let camera_model = match image.get_cahvor() {
        Some(cm) => cm,
        None => {
            return Err(anyhow!("Error: missing camera model from metadata"));
        }
    };

    let lv = camera_model.ls_to_look_vector(&ImageCoordinate {
        line: image.image.height as f64 / 2.0,
        sample: image.image.width as f64 / 2.0,
    })?;
    let d = lv.look_direction.normalized();
    Ok(d.y.atan2(d.x).rem_euclid(std::f64::consts::TAU))
}

#[allow(clippy::too_many_arguments)]
fn project_image(
    in_file: &str,
    azimuth_rotation: f64,
    size: usize,
    polar_view: PolarView,
    projection: Projection,
    transparent: bool,
    mono: bool,
    initial_origin: Option<Vector>,
    map_extent: Option<ExtentCont>,
    perspective: VerticalPerspective,
    downsample: DownsampleScale,
) -> Result<()> {
    let file_suffix = match &projection {
        Projection::Equirectangular
        | Projection::EqualArea
        | Projection::Perspective
        | Projection::Mercator => "cyl",
        _ => "pol",
    };

    let out_file = util::append_file_name(in_file, format!("-{}", file_suffix).as_str());

    let image = MarsImage::open(in_file)?;

    // Try to get the azimuth from the metadata first. If that fails, try the camera model.
    // If the camera model fails, just blow up because we won't be able to project the
    // image anyways
    let look_azimuth = -if let Ok(az) = mast_azimuth_from_metadata(&image) {
        az
    } else {
        mast_azimuth_from_camera_model(&image)?
    } + azimuth_rotation.to_radians();

    debug!("Azimuth from camera model: {}", look_azimuth.to_degrees());

    let composite_options = CompositeOptions {
        in_files: [in_file.to_string()].to_vec(),
        anaglyph: false,
        azimuth_rotation,
        max_edge_length_polar: size,
        polar_view,
        projection: ProjectionCont::from_projection(projection),
        draw_grid: false,
        transparent,
        initial_origin,
        map_extent,
        mono,
        downsample: Some(downsample),
        ..Default::default()
    };

    let canvas = create_composite(&composite_options)?;

    // Rebundle as a MarsImage with metadata
    let mut projected_mars_image = image.clone();
    projected_mars_image.image = canvas;

    let projection_parameters = match &projection {
        Projection::Equirectangular
        | Projection::EqualArea
        | Projection::Perspective
        | Projection::Mercator => {
            // Unrotated projection model

            let unrotated_map_extent = cylindrical::create_map_extent(&composite_options, &None)?;

            debug!("Unrotated Map Context: {:?}", unrotated_map_extent);

            ProjectionParameters::Cylindrical(CylindricalProjectionParameters {
                top_lat: unrotated_map_extent.top_lat,
                bottom_lat: unrotated_map_extent.bottom_lat,
                left_lon: unrotated_map_extent.left_lon,
                right_lon: unrotated_map_extent.right_lon,
                width: unrotated_map_extent.width,
                height: unrotated_map_extent.height,
                degrees_per_pixel: unrotated_map_extent.degrees_per_pixel,
                gridlines: false,
                grid_azimuth_step: 0,
                grid_elevation_step: 0,
                grid_data_value: 65535.0,
                transparent,
                azimuth_rotation,
                vertical_perspective: Perspective::from_vertical_perspective(perspective),
                downsample: Some(downsample.scalar()),
                mono,
            })
        }
        // All the others are polar at the moment
        _ => {
            let unrotated_map_extent = polar::create_map_extent(&composite_options, &None)?;

            debug!("Unrotated Map Context: {:?}", unrotated_map_extent);
            ProjectionParameters::Polar(PolarProjectionParameters {
                min_x: unrotated_map_extent.min_x,
                max_x: unrotated_map_extent.max_x,
                min_y: unrotated_map_extent.min_y,
                max_y: unrotated_map_extent.max_y,
                max_radius: unrotated_map_extent.max_radius,
                max_edge_length: unrotated_map_extent.max_edge_length,
                eye_height: unrotated_map_extent.eye_height,
                pole: match unrotated_map_extent.pole {
                    Pole::Zenith => metadata::Pole::Zenith,
                    Pole::Nadir => metadata::Pole::Nadir,
                },
                max_theta: unrotated_map_extent.max_theta,
                gridlines: false,
                grid_azimuth_step: 0,
                grid_elevation_step: 0,
                grid_data_value: 65535.0,
                transparent,
                azimuth_rotation,
                vertical_perspective: Perspective::from_vertical_perspective(perspective),
                downsample: Some(downsample.scalar()),
                mono,
            })
        }
    };

    projected_mars_image.metadata.mosaic = Some(Mosaic {
        projection: ImageProjection {
            projection: Projection::Equirectangular, // Eventually this won't be hardcoded as I add additional projections (polar, etc)
            parameters: projection_parameters,
        },
        sources: vec![MosaicInput {
            file: in_file.to_string(),
            gain: 0.0,
        }],
    });

    projected_mars_image.save(&out_file)
}

fn initial_origin_from_image_path(img_path: &str) -> Result<Option<Vector>> {
    let img = MarsImage::open(img_path)?;
    match img.get_cahvor() {
        Some(cahvore) => Ok(Some(cahvore.c())),
        None => Ok(None),
    }
}

impl RunnableSubcommand for Project {
    async fn run(&self) -> Result<()> {
        pb_set_print!();

        let in_files: Vec<String> = self.input_files.iter().map(|s| s.to_string()).collect();

        let azimuth_rotation: f64 = self.azimuth.unwrap_or(0.0);
        let size = self.size.unwrap_or(2048);
        let max_radius = self.distance.unwrap_or(25.0);
        let projection = self.projection.unwrap_or(Projection::Equirectangular);

        let downsample = DownsampleScale::from_scalar(self.downsample.unwrap_or(1))?;

        let polar_view = match self.perspective.unwrap_or_default() {
            VerticalPerspective::Sky => PolarView::Sky {
                max_zenith_deg: self.max_zenith_angle.unwrap_or(90.0),
            },
            VerticalPerspective::GroundAngle => PolarView::GroundAngle {
                max_zenith_deg: self.max_zenith_angle.unwrap_or(90.0),
            },
            VerticalPerspective::Ground => PolarView::Ground {
                max_radius,
                eye_height: self.eye_height,
            },
        };

        let initial_origin = initial_origin_from_image_path(in_files.first().unwrap())?;

        let map_ext = if projection.is_polar() {
            // For now, we want polar projected images to all have the same dimensions to make
            // assembling them easier. If the projection code determines the extent for each file
            // individually, the dimensions will be a little bit different. By determining a map
            // extent that would work for all the files, we can be sure the output dimensions
            // will match.
            Some(ExtentCont::determine_from_files(&CompositeOptions {
                in_files: in_files.to_vec(),
                anaglyph: false,
                azimuth_rotation,
                max_edge_length_polar: size,
                polar_view,
                projection: ProjectionCont::from_projection(projection),
                draw_grid: false,
                transparent: self.transparent,
                initial_origin,
                map_extent: None,
                mono: self.mono,
                downsample: Some(downsample),
                ..Default::default()
            })?)
        } else {
            // Doesn't matter so much for cylindrical. And by not supplying a map extent to cylindrical, it
            // will limit the output image size to just the image being projected (which is what we want in this case)
            None
        };

        in_files.par_iter().try_for_each(|in_file| {
            project_image(
                in_file,
                azimuth_rotation,
                size,
                polar_view,
                projection,
                self.transparent,
                self.mono,
                initial_origin,
                map_ext,
                self.perspective.unwrap_or_default(),
                downsample,
            )
            .map_err(|why| anyhow!("Error reprojecting image: {:?}", why))
        })?;

        pb_done!();
        Ok(())
    }
}
