use {
    clap::ValueEnum,
    image::{GrayImage, Luma},
};

/// Dithering algorithms
#[derive(Clone, Debug, ValueEnum)]
pub enum DitherMethod {
    None,
    FloydSteinberg,
    JarvisJudiceNinke,
    Stucki,
    Atkinson,
    Burkes,
    Sierra,
    SierraTwoRow,
    SierraLite,
    SierraFilter,
    ShiauFan,
    SimpleRow,
    StevensonArce,
    FalseDiffusion,
    Ordered2x2,
    Ordered4x4,
    Ordered8x8,
    BlueNoise,
    Random,
}

pub fn distribute_error(
    img: &mut GrayImage,
    x: u32,
    y: u32,
    error: i16,
    offsets: &[(i32, i32, i16)],
    divisor: i16,
) {
    let (width, height) = img.dimensions();

    for &(dx, dy, weight) in offsets {
        let nx = x as i32 + dx;
        let ny = y as i32 + dy;

        if nx >= 0 && nx < width as i32 && ny >= 0 && ny < height as i32 {
            let pixel = img.get_pixel(nx as u32, ny as u32)[0] as i16;
            let distributed_error = error * weight / divisor;
            let new_val = (pixel + distributed_error).clamp(0, 255) as u8;

            img.put_pixel(nx as u32, ny as u32, Luma([new_val]));
        }
    }
}

pub fn stevenson_arce_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[
                    (2, 0, 3),
                    (3, 0, 2),
                    (-3, 1, 2),
                    (-2, 1, 4),
                    (-1, 1, 5),
                    (0, 1, 4),
                    (1, 1, 2),
                    (-2, 2, 1),
                    (-1, 2, 2),
                    (0, 2, 2),
                    (1, 2, 1),
                    (-1, 3, 1),
                    (0, 3, 2),
                ],
                32,
            );
        }
    }
}

pub fn false_diffusion_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(img, x, y, error, &[(1, 0, 1), (2, 0, 1), (3, 0, 1)], 3);
        }
    }
}

pub fn sierra_filter_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[(1, 0, 4), (-1, 1, 3), (0, 1, 2), (1, 1, 1)],
                12,
            );
        }
    }
}

pub fn floyd_steinberg_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[(1, 0, 7), (-1, 1, 3), (0, 1, 5), (1, 1, 1)],
                16,
            );
        }
    }
}

pub fn jarvis_judice_ninke_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[
                    (1, 0, 7),
                    (2, 0, 5),
                    (-2, 1, 3),
                    (-1, 1, 5),
                    (0, 1, 7),
                    (1, 1, 5),
                    (2, 1, 3),
                    (-2, 2, 1),
                    (-1, 2, 3),
                    (0, 2, 5),
                    (1, 2, 3),
                    (2, 2, 1),
                ],
                48,
            );
        }
    }
}

pub fn stucki_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[
                    (1, 0, 8),
                    (2, 0, 4),
                    (-2, 1, 2),
                    (-1, 1, 4),
                    (0, 1, 8),
                    (1, 1, 4),
                    (2, 1, 2),
                    (-2, 2, 1),
                    (-1, 2, 2),
                    (0, 2, 4),
                    (1, 2, 2),
                    (2, 2, 1),
                ],
                42,
            );
        }
    }
}

pub fn atkinson_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[
                    (1, 0, 1),
                    (2, 0, 1),
                    (-1, 1, 1),
                    (0, 1, 1),
                    (1, 1, 1),
                    (0, 2, 1),
                ],
                8,
            );
        }
    }
}

pub fn burkes_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[
                    (1, 0, 8),
                    (2, 0, 4),
                    (-2, 1, 2),
                    (-1, 1, 4),
                    (0, 1, 8),
                    (1, 1, 4),
                    (2, 1, 2),
                ],
                32,
            );
        }
    }
}

pub fn sierra_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[
                    (1, 0, 5),
                    (2, 0, 3),
                    (-2, 1, 2),
                    (-1, 1, 4),
                    (0, 1, 5),
                    (1, 1, 4),
                    (2, 1, 2),
                    (-1, 2, 2),
                    (0, 2, 3),
                    (1, 2, 2),
                ],
                32,
            );
        }
    }
}

pub fn sierra_two_row_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[
                    (1, 0, 4),
                    (2, 0, 3),
                    (-2, 1, 1),
                    (-1, 1, 2),
                    (0, 1, 3),
                    (1, 1, 2),
                    (2, 1, 1),
                ],
                16,
            );
        }
    }
}

pub fn sierra_lite_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(img, x, y, error, &[(1, 0, 2), (-1, 1, 1), (0, 1, 1)], 4);
        }
    }
}

pub fn shiau_fan_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(
                img,
                x,
                y,
                error,
                &[(1, 0, 8), (-1, 1, 3), (0, 1, 4), (1, 1, 3)],
                18,
            );
        }
    }
}

pub fn simple_row_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let old_pixel = img.get_pixel(x, y)[0] as i16;
            let new_pixel = if old_pixel < threshold as i16 { 0 } else { 255 };
            let error = old_pixel - new_pixel;

            img.put_pixel(x, y, Luma([new_pixel as u8]));

            distribute_error(img, x, y, error, &[(1, 0, 1)], 1);
        }
    }
}

pub fn ordered_dither_2x2(img: &mut GrayImage) {
    const BAYER_MATRIX: [[u8; 2]; 2] = [[0, 2], [3, 1]];
    ordered_dither_with_matrix(img, &BAYER_MATRIX, 2, 4);
}

pub fn ordered_dither_4x4(img: &mut GrayImage) {
    const BAYER_MATRIX: [[u8; 4]; 4] =
        [[0, 8, 2, 10], [12, 4, 14, 6], [3, 11, 1, 9], [15, 7, 13, 5]];
    ordered_dither_with_matrix(img, &BAYER_MATRIX, 4, 16);
}

pub fn ordered_dither_8x8(img: &mut GrayImage) {
    const BAYER_MATRIX: [[u8; 8]; 8] = [
        [0, 32, 8, 40, 2, 34, 10, 42],
        [48, 16, 56, 24, 50, 18, 58, 26],
        [12, 44, 4, 36, 14, 46, 6, 38],
        [60, 28, 52, 20, 62, 30, 54, 22],
        [3, 35, 11, 43, 1, 33, 9, 41],
        [51, 19, 59, 27, 49, 17, 57, 25],
        [15, 47, 7, 39, 13, 45, 5, 37],
        [63, 31, 55, 23, 61, 29, 53, 21],
    ];
    ordered_dither_with_matrix(img, &BAYER_MATRIX, 8, 64);
}

pub fn ordered_dither_with_matrix<const N: usize>(
    img: &mut GrayImage,
    matrix: &[[u8; N]; N],
    size: usize,
    max_val: u16,
) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let pixel = img.get_pixel(x, y)[0] as u16;
            let threshold = (matrix[y as usize % size][x as usize % size] as u16) * 256 / max_val;
            let new_pixel = if pixel > threshold { 255 } else { 0 };
            img.put_pixel(x, y, Luma([new_pixel as u8]));
        }
    }
}

pub fn blue_noise_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let pixel = img.get_pixel(x, y)[0];

            let noise_offset = ((x * 73 + y * 151) % 64) as i16 - 32;
            let adjusted_threshold = (threshold as i16 + noise_offset).clamp(0, 255) as u8;

            let new_pixel = if pixel < adjusted_threshold { 0 } else { 255 };
            img.put_pixel(x, y, Luma([new_pixel]));
        }
    }
}

pub fn random_dither(img: &mut GrayImage, threshold: u8) {
    let (width, height) = img.dimensions();

    for y in 0..height {
        for x in 0..width {
            let pixel = img.get_pixel(x, y)[0];

            let seed = x * 1664525 + y * 1013904223;
            let random_offset = ((seed % 64) as i16) - 32;
            let adjusted_threshold = (threshold as i16 + random_offset).clamp(0, 255) as u8;

            let new_pixel = if pixel < adjusted_threshold { 0 } else { 255 };
            img.put_pixel(x, y, Luma([new_pixel]));
        }
    }
}
