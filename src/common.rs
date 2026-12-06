use image::Rgba;

#[repr(u16)]
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum NumImageFormat {
    Simple = 0,
    Simple2 = 1,
    SimpleWhithoutAlpha = 2,
    PrototypeRow = 3,
    CompressedRow = 4,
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

/// Structs that represnt rectangles of pixels
#[derive(Clone, Copy)]
pub struct Rect {
	x: u16,
	y: u16,
	width: u16,
	height: u16,
	color: u16,
}

impl Rect {
	pub fn new(x: u16, y: u16, color: u16) -> Self {
		Self {
			x: x,
			y: y,
			width: 1,
			height: 1,
			color: color,
        }
	}

    /// Add one to the rectangles's width
    pub fn up_width(mut self) -> Self{
        self.width += 1;
        self
    }

    /// Return an array that contain the informations about the rectangle
    pub fn to_le_bytes(&self) -> [u8; 10] {
        let mut bytes  = [0; 10];

        let x = self.x.to_le_bytes();
        bytes[0] = x[0];
        bytes[1] = x[1];

        let y = self.y.to_le_bytes();
        bytes[2] = y[0];
        bytes[3] = y[1];

        let width = self.width.to_le_bytes();
        bytes[4] = width[0];
        bytes[5] = width[1];

        let height = self.height.to_le_bytes();
        bytes[6] = height[0];
        bytes[7] = height[1];

        let color = self.color.to_le_bytes();
        bytes[8] = color[0];
        bytes[9] = color[1];

        bytes
    }

    /// Compress 10 bytes into only 7 bytes
    /// x and width : up to 320, (9 bits)
    /// y and height : up to 240 (8 bits)
    /// color : 2 bytes
    /// Shape :
    /// [y, height, first byte of x, first byte of width, last bit of x + last bit of width, first byte of color, second byte of color]
    pub fn to_7_bytes(self) -> [u8; 7] {
        let bytes: [u8; 10] = self.to_le_bytes();
        let mut dims: [u8; 7] = [0; 7];

        // y and height
        dims[0] = bytes[2];
        dims[1] = bytes[6];

        // 8 bits of x and width
        dims[2] = bytes[0];
        dims[3] = bytes[4];

        // last bit of x and width
        dims[4] = bytes[1] << 7 & 0b10000000;
        dims[4] = dims[4] | (bytes[5] << 6 & 0b1000000);

        // color
        dims[5] = bytes[8];
        dims[6] = bytes[9];

        dims
    }
}