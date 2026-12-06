use std::error::Error;
use std::fs;

use image::ImageReader;

use super::NumImageFormat;
use super::converter;


pub fn file_to_num_image(file_path: &str, format: NumImageFormat) -> Result<Vec<u8>, Box<dyn Error>> {
    // Load image
    let image_raw = ImageReader::open(file_path)?;
    let image_decode = image_raw.decode()?;

    let form: u16 = format as u16;
    let width: u16 = image_decode.width() as u16;
    let height: u16 = image_decode.height() as u16;

    // Max dimensions of the calculator's screen
    if width > 320 || height > 240 {
        println!("The image is too large; it cannot be displayed on the calculator, and some modes may not work properly.");
    }

    // Image to return
    let mut image_num: Vec<u8> = vec![];

    // Add image's format + images size
    image_num.extend(form.to_le_bytes());
    image_num.extend(width.to_le_bytes());
    image_num.extend(height.to_le_bytes());

    // Add pixels
    match format {
        NumImageFormat::Simple => converter::simple_converter(image_decode, &mut image_num),
        NumImageFormat::Simple2 => converter::simple2_converter(image_decode, &mut image_num),
        NumImageFormat::SimpleWhithoutAlpha => converter::simple_noalpha_converter(image_decode, &mut image_num),
        NumImageFormat::PrototypeRow => converter::prototype_row_converter(image_decode, &mut image_num),
        NumImageFormat::CompressedRow => converter::compressed_row_converter(image_decode, &mut image_num),
    }

    Ok(image_num)
}

/// Save image's vec into a file
pub fn save_numworks_image(data: Vec<u8>, file_name: &str) -> Result<(), Box<dyn Error>> {
    fs::write(file_name, data)?;
    Ok(())
}
