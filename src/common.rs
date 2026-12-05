use image::Rgba;

#[repr(u16)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NumImageFormat {
    Simple = 0,
    Simple2 = 1,
    SimpleWhithoutAlpha = 2,
    PrototypeRow = 3,
}

/// Numworks calculator support only RGB 565
pub fn rgb888_to_rgb565(color: Rgba<u8>) -> u16 {
    // Extract colors and shift bits
    let red = (color.0[0] >> 3) as u16;
    let green = (color.0[1] >> 2)  as u16;
    let blue = (color.0[2] >> 3)  as u16;

    // Return rgb 565
    ((red << 11) | (green << 5)) | blue
}

