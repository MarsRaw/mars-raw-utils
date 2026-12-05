use crate::subs::runnable::RunnableSubcommand;
use anyhow::Result;
use clap::Parser;
use mru::{
    composite::{CompositeOptions, ProjectionCont, create_composite},
    enums::{Projection, VerticalPerspective},
    projection::polar::PolarView,
};
use sciimg::path::PathToStringExt;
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

        let polar_view = match self.perspective.unwrap_or(VerticalPerspective::Ground) {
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

        let canvas = create_composite(&CompositeOptions {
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
            ..Default::default()
        })?;

        canvas.save(&output).expect("Failed to save image");

        pb_done!();
        Ok(())
    }
}
