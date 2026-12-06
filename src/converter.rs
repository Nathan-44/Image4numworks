use image::{DynamicImage, GenericImageView};
use crate::common::rgb888_to_rgb565;
use crate::common::Rect;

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

pub fn prototype_row_converter(image: DynamicImage, vec: &mut Vec<u8>) {
    // Get the image dimensions
    let width = image.width();
    let height = image.height();
	
    // Mutable variable useful later
	let mut current_color: i32 = -1;
	let mut is_init = false;
	let mut current_rect:Option<Rect> = None;

	// Temporary vector - not useful yet
	let mut temp: Vec<Rect> = vec!();

    // Iter over each pixel
    for y in 0..height {
        for x in 0..width {

            // Get the pixel and the color
            let pix = image.get_pixel(x, y);
            let color = rgb888_to_rgb565(pix);

            // Create a new rect if there isn't one already
            if !is_init  && pix.0[3] != 0 {
                is_init = true;
                current_color = color as i32;
                current_rect = Some(Rect::new(x as u16, y as u16, color));
            }

            else if pix.0[3] != 0 {
                // If the color is the same, the rectangle's width is increased
                if color == current_color as u16 {
                    let r = current_rect.unwrap().up_width();
                    current_rect = Some(r);
                }
                // Otherwise, the rectangle is saved and another one is created
                else {
                    temp.push(current_rect.unwrap());
                    current_rect = Some(Rect::new(x as u16, y as u16, color));
                    current_color = color as i32;
                }
            }

            // If the pixel is transparent, the rectangle is saved
            else {
                if let Some(r) = current_rect {
                    temp.push(r);
                }
                current_rect = None;
                is_init = false;
            }
        }
        // The rectangle is saved and the variables are reseted
        if let Some(rect) = current_rect {
            temp.push(rect);
        }
        current_rect = None;
        is_init = false;
    }

    // Append rect to the vec
    for r in temp {
        vec.extend(r.to_le_bytes());
    }

}

pub fn compressed_row_converter(image: DynamicImage, vec: &mut Vec<u8>) {
    // Get the image dimensions
    let width = image.width();
    let height = image.height();
	
    // Mutable variable useful later
	let mut current_color: i32 = -1;
	let mut is_init = false;
	let mut current_rect:Option<Rect> = None;

	// Temporary vector - not useful yet
	let mut temp: Vec<Rect> = vec!();

    // Iter over each pixel
    for y in 0..height {
        for x in 0..width {

            // Get the pixel and the color
            let pix = image.get_pixel(x, y);
            let color = rgb888_to_rgb565(pix);

            // Create a new rect if there isn't one already
            if !is_init  && pix.0[3] != 0 {
                is_init = true;
                current_color = color as i32;
                current_rect = Some(Rect::new(x as u16, y as u16, color));
            }

            else if pix.0[3] != 0 {
                // If the color is the same, the rectangle's width is increased
                if color == current_color as u16 {
                    let r = current_rect.unwrap().up_width();
                    current_rect = Some(r);
                }
                // Otherwise, the rectangle is saved and another one is created
                else {
                    temp.push(current_rect.unwrap());
                    current_rect = Some(Rect::new(x as u16, y as u16, color));
                    current_color = color as i32;
                }
            }

            // If the pixel is transparent, the rectangle is saved
            else {
                if let Some(r) = current_rect {
                    temp.push(r);
                }
                current_rect = None;
                is_init = false;
            }
        }
        // The rectangle is saved and the variables are reseted
        if let Some(rect) = current_rect {
            temp.push(rect);
        }
        current_rect = None;
        is_init = false;
    }

    // Append rect to the vec
    for r in temp {
        vec.extend(r.to_7_bytes());
    }

}

