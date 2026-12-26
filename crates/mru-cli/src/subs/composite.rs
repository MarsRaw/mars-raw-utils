use crate::subs::runnable::RunnableSubcommand;
use anyhow::Result;
use clap::Parser;
use mru::{
    composite::{CompositeOptions, ProjectionCont, create_composite},
    enums::{Projection, VerticalPerspective},
    marsimage::MarsImage,
    metadata::{
        self, CylindricalProjectionParameters, ImageProjection, Mosaic, MosaicInput, Perspective,
        PolarProjectionParameters, ProjectionParameters,
    },
    projection::{
        cylindrical,
        polar::{self, PolarView, Pole},
    },
};
use sciimg::{
    image::{DownsampleScale, SaveImage},
    path::PathToStringExt,
};
use stump;

pb_create_spinner!();

#[derive(Parser)]
#[command(author, version, about = "Create composite mosaic", long_about = None)]
pub struct Composite {
    #[arg(long, short, help = "Input images", num_args = 1..)]
    input_files: Vec<std::path::PathBuf>,

    #[arg(long, short, help = "Output image")]
    output: std::path::PathBuf,

    #[arg(long, short, help = "Anaglyph mode")]
    anaglyph: bool,

    #[arg(long, short, help = "Draw gridlines")]
    grid: bool,

    #[arg(
        long,
        short = 'G',
        help = "Value used for drawing gridlines. If value is fractional and 1.0 or less, it is taken as a percentage of the maximum data value (default: 65535.0)"
    )]
    grid_value: Option<f32>,

    #[arg(
        long,
        short = 'A',
        help = "Azimuth step of vertical gridlines, in degrees (default: 10)"
    )]
    grid_azimuth_step: Option<usize>,

    #[arg(
        long,
        short = 'E',
        help = "Elevation step of horizonal gridlines, in degrees (default: 10)"
    )]
    grid_elevation_step: Option<usize>,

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
        short = 'p',
        help = "Mosaic projection (default: equirectangular)"
    )]
    projection: Option<Projection>,

    #[arg(
        long,
        short = 'P',
        help = "Vertical perspective (ground, sky) for polar projections (default: ground)"
    )]
    perspective: Option<VerticalPerspective>,

    #[arg(
        long,
        short = 'e',
        help = "Override eye height (meters) for polar projections"
    )]
    eye_height: Option<f64>,

    #[arg(
        long,
        short = 'd',
        help = "Maximum distance (meters) for polar projections (default: 25.0)"
    )]
    distance: Option<f64>,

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

impl RunnableSubcommand for Composite {
    async fn run(&self) -> Result<()> {
        pb_set_print!();

        let in_files: Vec<String> = self.input_files.iter().map(|s| s.to_string()).collect();

        let output = self.output.to_string();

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

        let composite_options = CompositeOptions {
            in_files,
            anaglyph: self.anaglyph,
            azimuth_rotation,
            max_edge_length_polar: size,
            polar_view,
            projection: ProjectionCont::from_projection(projection),
            draw_grid: self.grid,
            transparent: self.transparent,
            initial_origin: None,
            grid_data_value: self.grid_value.unwrap_or(65535.0),
            grid_azimuth_step: self.grid_azimuth_step.unwrap_or(10),
            grid_elevation_step: self.grid_elevation_step.unwrap_or(10),
            mono: self.mono,
            downsample: Some(downsample),
            ..Default::default()
        };

        let canvas = create_composite(&composite_options)?;

        let mut image = MarsImage::from_image(&canvas, mru::enums::Instrument::None);

        let projection_parameters = match &projection {
            Projection::Equirectangular
            | Projection::EqualArea
            | Projection::Perspective
            | Projection::Mercator => {
                let unrotated_map_extent =
                    cylindrical::create_map_extent(&composite_options, &None)?;

                ProjectionParameters::Cylindrical(CylindricalProjectionParameters {
                    top_lat: unrotated_map_extent.top_lat,
                    bottom_lat: unrotated_map_extent.bottom_lat,
                    left_lon: unrotated_map_extent.left_lon,
                    right_lon: unrotated_map_extent.right_lon,
                    width: unrotated_map_extent.width,
                    height: unrotated_map_extent.height,
                    degrees_per_pixel: unrotated_map_extent.degrees_per_pixel,
                    gridlines: self.grid,
                    grid_azimuth_step: self.grid_azimuth_step.unwrap_or(10),
                    grid_elevation_step: self.grid_elevation_step.unwrap_or(10),
                    grid_data_value: self.grid_value.unwrap_or(65535.0),
                    transparent: self.transparent,
                    azimuth_rotation,
                    vertical_perspective: Perspective::from_vertical_perspective(
                        self.perspective.unwrap_or_default(),
                    ),
                    mono: self.mono,
                    downsample: self.downsample,
                })
            }
            _ => {
                let unrotated_map_extent = polar::create_map_extent(&composite_options, &None)?;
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
                    gridlines: self.grid,
                    grid_azimuth_step: self.grid_azimuth_step.unwrap_or(10),
                    grid_elevation_step: self.grid_elevation_step.unwrap_or(10),
                    grid_data_value: self.grid_value.unwrap_or(65535.0),
                    transparent: self.transparent,
                    azimuth_rotation,
                    vertical_perspective: Perspective::from_vertical_perspective(
                        self.perspective.unwrap_or_default(),
                    ),
                    mono: self.mono,
                    downsample: self.downsample,
                })
            }
        };

        let sources: Vec<MosaicInput> = self
            .input_files
            .iter()
            .map(|f| MosaicInput {
                file: f.to_string(),
                gain: 0.0,
            })
            .collect();

        image.metadata.mosaic = Some(Mosaic {
            projection: ImageProjection {
                projection,
                parameters: projection_parameters,
            },
            sources,
        });
        image.save(&output).expect("Failed to save image");

        pb_done!();
        Ok(())
    }
}
