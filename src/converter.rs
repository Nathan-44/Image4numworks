use image::{DynamicImage, GenericImageView};
use crate::common::rgb888_to_rgb565;

/// Transform an image into a vector of u8 representing RGB data
/// A list of pixels, row by row
/// A transparent pixel is marked by a flag
pub fn simple_converter(image: DynamicImage, vec: &mut Vec<u8>) {
    // Get the image dimensions
    let width = image.width();
    let height = image.height();

    // Iterate over each pixel
    for y in 0..height {
        for x in 0..width {
            let pix = image.get_pixel(x, y);

            // If the pixel is fully transparent, store black and set the transparency flag
            if pix.0[3] == 0 {
                let color: u16 = 0;
                let flag: u8 = 1;

                vec.extend(color.to_le_bytes());
                vec.extend(flag.to_le_bytes());
                continue;
            }
            let color = rgb888_to_rgb565(pix);

            let flag: u8 = 0;

            // Append the pixel color and flag to the vector
            vec.extend(color.to_le_bytes());
            vec.extend(flag.to_le_bytes());
        }
    }
}

/// Transform an image into a vector of u8 representing RGB data
/// A list of pixels, row by row
/// Transparent pixels are represented by a reserved color value.
pub fn simple2_converter(image: DynamicImage, vec: &mut Vec<u8>) {
    // Get the image dimensions
    let width = image.width();
    let height = image.height();

    // Iterate over each pixel
    for y in 0..height {
        for x in 0..width {
            let pix = image.get_pixel(x, y);

            // If the pixel is fully transparent, use a reserved color value
            if pix.0[3] == 0 {
                let color: u16 = 1;

                vec.extend(color.to_le_bytes());
                continue;
            }

            let mut color = rgb888_to_rgb565(pix);
            if color == 1 {
                color = 2
            }

            // Append the pixel color to the vector
            vec.extend(color.to_le_bytes());
        }
    }
}

/// Transform an image into a vector of u8 representing RGB data
/// A list of pixels, row by row
/// The transparent pixels aren't marked
pub fn simple_noalpha_converter(image: DynamicImage, vec: &mut Vec<u8>) {
    // Get the image dimensions
    let width = image.width();
    let height = image.height();

    // Iterate over each pixel
    for y in 0..height {
        for x in 0..width {
            let pix = image.get_pixel(x, y);

            // Append the pixel color to the vector
            let color = rgb888_to_rgb565(pix);
            vec.extend(color.to_le_bytes());
        }
    }
}
