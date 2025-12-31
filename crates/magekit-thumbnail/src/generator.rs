//! Thumbnail generator trait and implementations

use magekit_core::Result;
use std::path::Path;

/// Thumbnail data
#[derive(Debug)]
pub struct ThumbnailData {
    pub width: u32,
    pub height: u32,
    pub data: Vec<u8>, // RGBA format
}

/// Thumbnail generator trait
pub trait ThumbnailGenerator: Send + Sync {
    fn can_generate(&self, path: &Path) -> bool;
    fn generate(&self, path: &Path, size: u32) -> Result<ThumbnailData>;
}

/// Image generator using Rust libraries
pub struct ImageGenerator;

impl ImageGenerator {
    pub fn new() -> Self {
        Self
    }

    fn is_supported_format(path: &Path) -> bool {
        if let Some(ext) = path.extension() {
            let ext = ext.to_string_lossy().to_lowercase();
            matches!(
                ext.as_str(),
                "png" | "jpg" | "jpeg" | "webp" | "gif" | "bmp" | "ico" | "tiff" | "tif"
            )
        } else {
            false
        }
    }
}

impl ThumbnailGenerator for ImageGenerator {
    fn can_generate(&self, path: &Path) -> bool {
        Self::is_supported_format(path)
    }

    fn generate(&self, path: &Path, size: u32) -> Result<ThumbnailData> {
        use fast_image_resize::{images::Image, PixelType, ResizeAlg, ResizeOptions, Resizer};
        use image::GenericImageView;

        // Load image
        let img = image::open(path).map_err(|e| {
            magekit_core::Error::Thumbnail(format!("Failed to open image: {}", e))
        })?;

        let (orig_width, orig_height) = img.dimensions();

        // Calculate target dimensions maintaining aspect ratio
        let (target_width, target_height) = if orig_width > orig_height {
            let ratio = size as f32 / orig_width as f32;
            (size, (orig_height as f32 * ratio).max(1.0) as u32)
        } else {
            let ratio = size as f32 / orig_height as f32;
            ((orig_width as f32 * ratio).max(1.0) as u32, size)
        };

        // Convert to RGBA
        let rgba = img.to_rgba8();

        // Create source image for fast_image_resize
        let src_image = Image::from_vec_u8(
            orig_width,
            orig_height,
            rgba.into_raw(),
            PixelType::U8x4,
        )
        .map_err(|e| magekit_core::Error::Thumbnail(format!("Failed to create image: {}", e)))?;

        // Create destination image
        let mut dst_image = Image::new(target_width, target_height, PixelType::U8x4);

        // Resize
        let mut resizer = Resizer::new();
        let options = ResizeOptions::new().resize_alg(ResizeAlg::Convolution(
            fast_image_resize::FilterType::Lanczos3,
        ));

        resizer
            .resize(&src_image, &mut dst_image, &options)
            .map_err(|e| magekit_core::Error::Thumbnail(format!("Failed to resize: {}", e)))?;

        Ok(ThumbnailData {
            width: target_width,
            height: target_height,
            data: dst_image.into_vec(),
        })
    }
}

impl Default for ImageGenerator {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::NamedTempFile;

    #[test]
    fn test_image_generator() {
        // Create a simple 100x100 red PNG
        let file = NamedTempFile::new().unwrap();
        let img = image::RgbaImage::from_fn(100, 100, |_, _| image::Rgba([255, 0, 0, 255]));
        img.save_with_format(file.path(), image::ImageFormat::Png)
            .unwrap();

        let generator = ImageGenerator::new();
        assert!(generator.can_generate(file.path()));

        let thumbnail = generator.generate(file.path(), 64).unwrap();
        assert!(thumbnail.width <= 64);
        assert!(thumbnail.height <= 64);
        assert_eq!(thumbnail.data.len(), (thumbnail.width * thumbnail.height * 4) as usize);
    }
}
