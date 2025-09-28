#![allow(clippy::too_many_arguments)]

use {
    crate::{dithering::*, utils::rgb_to_luma_weighted},
    anyhow::Result,
    image::{GenericImageView, GrayImage, imageops::FilterType},
};

pub mod app;
pub mod cli;
pub mod dithering;
pub mod examples;
pub mod utils;

pub fn image_to_braille(
    path: &str,
    target_height: u32,
    target_width: Option<u32>,
    threshold: u8,
    dither_method: &DitherMethod,
    invert: bool,
    filter_type: impl Into<FilterType>,
    width_correction: f32,
    luminance_weights: Option<(f32, f32, f32)>,
) -> Result<String, String> {
    let img = image::open(path).map_err(|e| format!("Failed to open image: {}", e))?;
    let (width, height) = img.dimensions();

    let new_width = if let Some(w) = target_width {
        w
    } else {
        (width as f32 * (target_height as f32 / height as f32) * width_correction) as u32
    };

    let new_width = if new_width < 2 { 2 } else { new_width / 2 * 2 };

    let img = img.resize(new_width, target_height, filter_type.into());

    let mut gray = if let Some(weights) = luminance_weights {
        rgb_to_luma_weighted(&img, weights)
    } else {
        img.to_luma8()
    };

    if invert {
        for pixel in gray.pixels_mut() {
            pixel.0[0] = 255 - pixel.0[0];
        }
    }

    match dither_method {
        DitherMethod::FloydSteinberg => floyd_steinberg_dither(&mut gray, threshold),
        DitherMethod::JarvisJudiceNinke => jarvis_judice_ninke_dither(&mut gray, threshold),
        DitherMethod::Stucki => stucki_dither(&mut gray, threshold),
        DitherMethod::Atkinson => atkinson_dither(&mut gray, threshold),
        DitherMethod::Burkes => burkes_dither(&mut gray, threshold),
        DitherMethod::Sierra => sierra_dither(&mut gray, threshold),
        DitherMethod::SierraTwoRow => sierra_two_row_dither(&mut gray, threshold),
        DitherMethod::SierraLite => sierra_lite_dither(&mut gray, threshold),
        DitherMethod::ShiauFan => shiau_fan_dither(&mut gray, threshold),
        DitherMethod::SimpleRow => simple_row_dither(&mut gray, threshold),
        DitherMethod::Ordered2x2 => ordered_dither_2x2(&mut gray),
        DitherMethod::Ordered4x4 => ordered_dither_4x4(&mut gray),
        DitherMethod::Ordered8x8 => ordered_dither_8x8(&mut gray),
        DitherMethod::BlueNoise => blue_noise_dither(&mut gray, threshold),
        DitherMethod::Random => random_dither(&mut gray, threshold),
        DitherMethod::StevensonArce => stevenson_arce_dither(&mut gray, threshold),
        DitherMethod::FalseDiffusion => false_diffusion_dither(&mut gray, threshold),
        DitherMethod::SierraFilter => sierra_filter_dither(&mut gray, threshold),
        DitherMethod::Koenig => koenig_dither(&mut gray, threshold),
        DitherMethod::None => {}
    }

    Ok(gray_to_braille(
        &gray,
        threshold,
        matches!(dither_method, DitherMethod::None),
    ))
}

pub fn gray_to_braille(img: &GrayImage, threshold: u8, use_threshold: bool) -> String {
    let mut result = String::new();
    let (width, height) = img.dimensions();

    let braille_offsets = [
        (0, 0),
        (0, 1),
        (0, 2),
        (1, 0),
        (1, 1),
        (1, 2),
        (0, 3),
        (1, 3),
    ];

    let mut y = 0;
    while y < height {
        let mut x = 0;
        while x < width {
            let mut braille_char = 0u8;

            for (i, &(dx, dy)) in braille_offsets.iter().enumerate() {
                let px = x + dx;
                let py = y + dy;
                if px < width && py < height {
                    let pixel = img.get_pixel(px, py)[0];

                    let is_dark = if use_threshold {
                        pixel < threshold
                    } else {
                        pixel == 0
                    };

                    if is_dark {
                        braille_char |= 1 << i;
                    }
                }
            }

            result.push(std::char::from_u32(0x2800 + braille_char as u32).unwrap());
            x += 2;
        }
        result.push('\n');
        y += 4;
    }

    result
}
