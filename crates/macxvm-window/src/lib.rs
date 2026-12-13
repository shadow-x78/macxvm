// MacXVM - window host primitives (Apache-2.0)
// https://github.com/shadow-x78/macxvm

use serde::{Deserialize, Serialize};

pub const MAX_DIMENSION: u32 = 16_384;
pub const MAX_PIXELS: u64 = 64 * 1024 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Size {
    pub width: u32,
    pub height: u32,
}

impl Size {
    pub fn new(width: u32, height: u32) -> Result<Self, WindowError> {
        if width == 0 || height == 0 || width > MAX_DIMENSION || height > MAX_DIMENSION {
            return Err(WindowError::InvalidSize { width, height });
        }
        if u64::from(width) * u64::from(height) > MAX_PIXELS {
            return Err(WindowError::TooManyPixels {
                width,
                height,
                limit: MAX_PIXELS,
            });
        }
        Ok(Self { width, height })
    }

    pub fn pixels(self) -> usize {
        self.width as usize * self.height as usize
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub struct Rect {
    pub x: i32,
    pub y: i32,
    pub width: u32,
    pub height: u32,
}

impl Rect {
    pub fn right(self) -> i64 {
        i64::from(self.x) + i64::from(self.width)
    }

    pub fn bottom(self) -> i64 {
        i64::from(self.y) + i64::from(self.height)
    }

    pub fn clamp(self, bounds: Size) -> Option<Rect> {
        let x0 = self.x.max(0).min(bounds.width as i32);
        let y0 = self.y.max(0).min(bounds.height as i32);
        let x1 = self.right().min(bounds.width as i64).max(0);
        let y1 = self.bottom().min(bounds.height as i64).max(0);
        if x1 <= i64::from(x0) || y1 <= i64::from(y0) {
            return None;
        }
        Some(Rect {
            x: x0,
            y: y0,
            width: (x1 - i64::from(x0)) as u32,
            height: (y1 - i64::from(y0)) as u32,
        })
    }
}

#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum WindowError {
    #[error("invalid window size {width}x{height}")]
    InvalidSize { width: u32, height: u32 },
    #[error("{width}x{height} exceeds the {limit}-pixel bound")]
    TooManyPixels { width: u32, height: u32, limit: u64 },
    #[error("the source frame is {actual:?}, expected {expected:?}")]
    FrameMismatch { expected: Size, actual: Size },
    #[error("the crop is outside the frame")]
    CropOutside,
}

pub fn crop_rgba(source: &[u8], source_size: Size, crop: Rect) -> Result<Vec<u8>, WindowError> {
    if source.len() != source_size.pixels() * 4 {
        return Err(WindowError::FrameMismatch {
            expected: source_size,
            actual: Size {
                width: 0,
                height: 0,
            },
        });
    }
    let crop = crop.clamp(source_size).ok_or(WindowError::CropOutside)?;
    let mut out = Vec::with_capacity(crop.width as usize * crop.height as usize * 4);
    for row in 0..crop.height {
        let src_y = crop.y as u32 + row;
        let start = (src_y as usize * source_size.width as usize + crop.x as usize) * 4;
        let end = start + crop.width as usize * 4;
        out.extend_from_slice(&source[start..end]);
    }
    Ok(out)
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WindowDescriptor {
    pub id: u64,
    pub title: String,
    pub bounds: Rect,
    pub bundle_id: String,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_are_bounded() {
        assert!(Size::new(1920, 1080).is_ok());
        assert!(Size::new(0, 1080).is_err());
        assert!(Size::new(MAX_DIMENSION + 1, 10).is_err());
        assert!(Size::new(16_384, 16_384).is_err());
    }

    #[test]
    fn rects_clamp_to_the_frame() {
        let clamped = Rect {
            x: -10,
            y: -10,
            width: 50,
            height: 50,
        }
        .clamp(Size::new(100, 100).unwrap())
        .unwrap();
        assert_eq!(
            clamped,
            Rect {
                x: 0,
                y: 0,
                width: 40,
                height: 40
            }
        );
    }

    #[test]
    fn crop_copies_the_right_rows() {
        let size = Size::new(4, 4).unwrap();
        let mut source = vec![0u8; size.pixels() * 4];
        for (i, byte) in source.iter_mut().enumerate() {
            *byte = i as u8;
        }
        let crop = Rect {
            x: 1,
            y: 1,
            width: 2,
            height: 2,
        };
        let out = crop_rgba(&source, size, crop).unwrap();
        assert_eq!(out.len(), 2 * 2 * 4);
        assert_eq!(&out[0..4], &source[20..24]);
    }

    #[test]
    fn a_short_frame_is_refused() {
        let size = Size::new(4, 4).unwrap();
        assert!(crop_rgba(
            &[0u8; 10],
            size,
            Rect {
                x: 0,
                y: 0,
                width: 1,
                height: 1
            }
        )
        .is_err());
    }
}
