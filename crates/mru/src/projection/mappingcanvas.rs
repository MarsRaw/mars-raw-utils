use anyhow::{Result, anyhow};
use sciimg::{
    camera::{cahvore::Cahvore, model::ImageCoordinate},
    drawable::Point,
    image::{DownsampleImage, DownsampleScale, Image},
    quaternion::Quaternion,
    vector::Vector,
};

use crate::{
    composite::{CompositeOptions, ProjectionCont},
    enums::Eye,
    marsimage::MarsImage,
    projection::{
        self,
        cylindrical::{self},
        polar::{self},
    },
    util,
};

pub trait MapExtent {
    type Error;

    fn create_new_from_files(
        options: &CompositeOptions,
        quat: &Option<Quaternion>,
    ) -> Result<Self, Self::Error>
    where
        Self: Sized;
}

pub trait MappingCanvas {
    fn anaglyph(&self) -> bool;

    fn mono(&self) -> bool;

    fn draw_grid(&mut self, data_value: f32, azimuth_step: usize, elevation_step: usize);

    fn paint_tri(&mut self, p0: &Point, p1: &Point, p2: &Point, avg_pixels: bool, eye: Eye);

    fn image_ls_to_map_xy(
        &self,
        model: &Cahvore,
        img_ls: &ImageCoordinate,
        origin_diff: &Vector,
    ) -> Result<Option<ImageCoordinate>>;

    fn final_image(&self) -> Image;
}

type DynMappingCanvas = Box<dyn MappingCanvas>;

pub fn project_file_to_canvas<Mc: MappingCanvas + ?Sized>(
    options: &CompositeOptions,
    canvas: &mut Mc,
    input_file: &str,
    initial_origin: &Vector,
) -> Result<()> {
    let inputs_are_mono = options.mono;

    // Canvas will be mono if user requested mono but not anaglyph (anaglyph forces multichannel on cylindrical)
    let canvas_is_mono = canvas.mono();

    let mut img = match inputs_are_mono {
        true => MarsImage::open(input_file)?.to_grayscale()?,
        false => MarsImage::open(input_file)?,
    };

    if let Some(downsample) = options.downsample
        && downsample != DownsampleScale::ScaleFactor1
    {
        img.downsample(downsample)?;
    }

    let subframe = img.get_subframe_region();
    let scale_factor = img.get_scale_factor();

    let input_model = match img.get_cahvor() {
        Some(input_model) => input_model,
        None => return Err(anyhow!("CAHVOR not found for image, cannot continue")),
    };

    let eye = if canvas.anaglyph() {
        match util::filename_char_at_pos(input_file, 1) {
            'R' => Eye::Right,
            'L' => Eye::Left,
            _ => Eye::DontCare,
        }
    } else {
        Eye::DontCare
    };

    // input_model = input_model.scale(scale_factor as f64, scale_factor as f64);

    let (band_0, band_1, band_2) = match inputs_are_mono {
        true => (
            Some(img.image.get_band(0)),
            Some(img.image.get_band(0)),
            Some(img.image.get_band(0)),
        ),
        false => (
            Some(img.image.get_band(0)),
            Some(img.image.get_band(1)),
            Some(img.image.get_band(2)),
        ),
    };

    let origin_diff = input_model.c().subtract(initial_origin);

    let w = img.image.width;
    let h = img.image.height;

    let default_point = match canvas_is_mono {
        true => Point::default(),
        false => Point::default_rgb(),
    };

    let mut top = vec![default_point.clone(); w];
    let mut top_bool = vec![false; w];

    let mut bot = vec![default_point; w];
    let mut bot_bool = vec![false; w];

    let reuse_point = |pt_list: &mut Vec<Point>, x: usize, y: usize, ls: &ImageCoordinate| {
        if canvas_is_mono {
            pt_list[x].reuse_mono(ls.sample, ls.line, band_0.unwrap().get(x, y) as f64);
        } else {
            pt_list[x].reuse_rgb(
                ls.sample,
                ls.line,
                band_0.unwrap().get(x, y) as f64,
                band_1.unwrap().get(x, y) as f64,
                band_2.unwrap().get(x, y) as f64,
            );
        }
    };

    let project_point = |canvas: &mut Mc,
                         x: usize,
                         y: usize,
                         pt_list: &mut Vec<Point>,
                         bl_list: &mut Vec<bool>|
     -> Result<()> {
        let ls = canvas.image_ls_to_map_xy(
            &input_model,
            &ImageCoordinate {
                line: ((y + subframe.start_line) * scale_factor) as f64,
                sample: ((x + subframe.start_sample) * scale_factor) as f64,
            },
            &origin_diff,
        )?;

        bl_list[x] = ls.map(|ls| reuse_point(pt_list, x, y, &ls)).is_some();
        Ok(())
    };

    let project_row = |canvas: &mut Mc,
                       row: usize,
                       pt_list: &mut Vec<Point>,
                       bl_list: &mut Vec<bool>|
     -> Result<()> {
        for x in 0..w {
            project_point(canvas, x, row, pt_list, bl_list)?;
        }
        Ok(())
    };

    // Prime the first row...
    project_row(canvas, 0, &mut top, &mut top_bool)?;

    for y in 0..(h - 1) {
        project_row(canvas, y + 1, &mut bot, &mut bot_bool)?;

        for x in 0..(w - 1) {
            if !band_0.unwrap().get_mask_at_point(x, y) || !img.image.get_alpha_at(x, y) {
                continue;
            }

            let (tl_b, tr_b, bl_b, br_b) =
                (top_bool[x], top_bool[x + 1], bot_bool[x], bot_bool[x + 1]);

            let (tl_p, tr_p, bl_p, br_p) = (&top[x], &top[x + 1], &bot[x], &bot[x + 1]);

            if tl_b && bl_b && tr_b {
                canvas.paint_tri(tl_p, bl_p, tr_p, false, eye);
            }

            if tr_b && bl_b && br_b {
                canvas.paint_tri(tr_p, bl_p, br_p, false, eye);
            }
        }

        std::mem::swap(&mut top, &mut bot); // old bottom becomes new top
        std::mem::swap(&mut top_bool, &mut bot_bool); // old bottom becomes new top
    }

    Ok(())
}

fn project_files_to_canvas<Mc: MappingCanvas + ?Sized>(
    options: &CompositeOptions,
    initial_origin: &Vector,
    canvas: &mut Mc,
) -> Result<Image> {
    if options.draw_grid {
        // By default, the data value is taken literally as a specific value used to draw the grid lines.
        // However, if the value is 1.0 or less it is taken as a percentage of the maximum data value (65535).
        // If the provided value exceeds the maximum amount, we cut that off.
        let grid_data_value = if options.grid_data_value > 65535.0 {
            65535.0
        } else if options.grid_data_value > 1.0 {
            options.grid_data_value
        } else {
            options.grid_data_value * 65535.0
        };

        canvas.draw_grid(
            grid_data_value,
            options.grid_azimuth_step,
            options.grid_elevation_step,
        );
    }

    options
        .in_files
        .iter()
        .try_for_each(|in_file| project_file_to_canvas(options, canvas, in_file, initial_origin))?;

    Ok(canvas.final_image())
}

pub fn create_composite(options: &CompositeOptions) -> Result<Image> {
    let quat = Quaternion::from_pitch_roll_yaw(0.0, 0.0, options.azimuth_rotation.to_radians());

    let mut canvas: DynMappingCanvas = match options.projection {
        ProjectionCont::Polar(_) => {
            let extent = projection::polar::create_map_extent(options, &Some(quat))?;
            Box::new(polar::create_map_canvas(options, &Some(quat), &extent))
        }
        ProjectionCont::Cylindrical(_) => {
            let extent = projection::cylindrical::create_map_extent(options, &Some(quat))?;
            Box::new(cylindrical::create_map_canvas(
                options,
                &Some(quat),
                &extent,
            ))
        }
    };

    let first_image = MarsImage::open(&options.in_files[0])?;

    let initial_origin = match options.initial_origin {
        Some(io) => io.to_owned(),
        None => {
            if let Some(model) = first_image.get_cahvor() {
                model.c()
            } else {
                return Err(anyhow!("Error: Cannot determine initial camera origin"));
            }
        }
    };

    project_files_to_canvas(options, &initial_origin, &mut *canvas)?;

    Ok(canvas.final_image())
}
