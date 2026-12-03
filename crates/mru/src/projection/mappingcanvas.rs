use anyhow::{Result, anyhow};
use sciimg::{
    camera::{cahvore::Cahvore, model::ImageCoordinate},
    drawable::{Point, Triangle},
    image::Image,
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

    fn draw_grid(&mut self, data_value: f32, azimuth_step: usize, elevation_step: usize);

    fn paint_tri(&mut self, tri: &Triangle, avg_pixels: bool, eye: Eye);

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
    canvas: &mut Mc,
    input_file: &str,
    initial_origin: &Vector,
) -> Result<()> {
    let img = MarsImage::open(input_file)?;

    let subframe = img.get_subframe_region();
    let scale_factor = img.get_scale_factor();

    let mut input_model = match img.get_cahvor() {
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

    input_model = input_model.scale(scale_factor as f64, scale_factor as f64);

    let band_0 = img.image.get_band(0);
    let band_1 = img.image.get_band(1);
    let band_2 = img.image.get_band(2);

    let origin_diff = input_model.c().subtract(initial_origin);

    for x in 0..(img.image.width - 1) {
        for y in 0..(img.image.height - 1) {
            if !band_0.get_mask_at_point(x, y) || !img.image.get_alpha_at(x, y) {
                continue;
            }

            let full_frame_x = (x + subframe.x) * scale_factor;
            let full_frame_y = (y + subframe.y) * scale_factor;

            let tl_ls = canvas
                .image_ls_to_map_xy(
                    &input_model,
                    &ImageCoordinate {
                        line: full_frame_y as f64,
                        sample: full_frame_x as f64,
                    },
                    &origin_diff,
                )?
                .map(|ls| {
                    Point::create_rgb(
                        ls.sample,
                        ls.line,
                        band_0.get(x, y) as f64,
                        band_1.get(x, y) as f64,
                        band_2.get(x, y) as f64,
                    )
                });

            let tr_ls = canvas
                .image_ls_to_map_xy(
                    &input_model,
                    &ImageCoordinate {
                        line: full_frame_y as f64,
                        sample: (full_frame_x + scale_factor) as f64,
                    },
                    &origin_diff,
                )?
                .map(|ls| {
                    Point::create_rgb(
                        ls.sample,
                        ls.line,
                        band_0.get(x + 1, y) as f64,
                        band_1.get(x + 1, y) as f64,
                        band_2.get(x + 1, y) as f64,
                    )
                });

            let bl_ls = canvas
                .image_ls_to_map_xy(
                    &input_model,
                    &ImageCoordinate {
                        line: (full_frame_y + scale_factor) as f64,
                        sample: full_frame_x as f64,
                    },
                    &origin_diff,
                )?
                .map(|ls| {
                    Point::create_rgb(
                        ls.sample,
                        ls.line,
                        band_0.get(x, y + 1) as f64,
                        band_1.get(x, y + 1) as f64,
                        band_2.get(x, y + 1) as f64,
                    )
                });

            let br_ls = canvas
                .image_ls_to_map_xy(
                    &input_model,
                    &ImageCoordinate {
                        line: (full_frame_y + scale_factor) as f64,
                        sample: (full_frame_x + scale_factor) as f64,
                    },
                    &origin_diff,
                )?
                .map(|ls| {
                    Point::create_rgb(
                        ls.sample,
                        ls.line,
                        band_0.get(x + 1, y + 1) as f64,
                        band_1.get(x + 1, y + 1) as f64,
                        band_2.get(x + 1, y + 1) as f64,
                    )
                });

            if let Some(tl) = &tl_ls
                && let Some(bl) = &bl_ls
                && let Some(tr) = &tr_ls
            {
                canvas.paint_tri(
                    &Triangle {
                        p0: tl.to_owned(),
                        p1: bl.to_owned(),
                        p2: tr.to_owned(),
                    },
                    false,
                    eye,
                );
            }

            if let Some(tr) = &tr_ls
                && let Some(bl) = &bl_ls
                && let Some(br) = &br_ls
            {
                canvas.paint_tri(
                    &Triangle {
                        p0: tr.to_owned(),
                        p1: bl.to_owned(),
                        p2: br.to_owned(),
                    },
                    false,
                    eye,
                );
            }
        }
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
        .try_for_each(|in_file| project_file_to_canvas(canvas, in_file, initial_origin))?;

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
