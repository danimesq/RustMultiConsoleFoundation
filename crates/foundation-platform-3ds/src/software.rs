//! Small CPU renderer shared by the 3DS backend and host-side unit tests.
//!
//! It renders Foundation RGBA commands into BGR8 pixels. The Horizon adapter
//! copies those pixels into libctru's portrait-oriented framebuffer layout.

use std::collections::HashMap;

use foundation_runtime::{DrawCommand, Rect, RgbaImage, RuntimeError, TextureId};

/// Rasterize ordered commands into tightly packed, row-major BGR8 pixels.
pub(crate) fn rasterize(
    width: usize,
    height: usize,
    commands: &[DrawCommand],
    textures: &HashMap<TextureId, RgbaImage>,
) -> Result<Vec<u8>, RuntimeError> {
    if width == 0 || height == 0 {
        return Err(RuntimeError::InvalidConfig("display dimensions must be non-zero"));
    }

    let len = width
        .checked_mul(height)
        .and_then(|pixels| pixels.checked_mul(3))
        .ok_or(RuntimeError::InvalidConfig("display dimensions overflow"))?;
    let mut pixels = vec![0_u8; len];

    for command in commands {
        match command {
            DrawCommand::Clear { rgba } => clear(&mut pixels, *rgba),
            DrawCommand::Rect { rect, rgba } => {
                fill_rect(&mut pixels, width, height, *rect, *rgba);
            }
            DrawCommand::Texture {
                texture,
                source,
                destination,
                flip_horizontal,
            } => {
                let image = textures.get(texture).ok_or_else(|| {
                    RuntimeError::Host(format!("unknown 3DS texture ID {}", texture.0))
                })?;
                blit_texture(
                    &mut pixels,
                    width,
                    height,
                    image,
                    *source,
                    *destination,
                    *flip_horizontal,
                );
            }
        }
    }

    Ok(pixels)
}

fn clear(surface: &mut [u8], rgba: [u8; 4]) {
    let color = [rgba[2], rgba[1], rgba[0]];
    for pixel in surface.chunks_exact_mut(3) {
        pixel.copy_from_slice(&color);
    }
}

fn fill_rect(
    surface: &mut [u8],
    surface_width: usize,
    surface_height: usize,
    rect: Rect,
    rgba: [u8; 4],
) {
    if rect.width == 0 || rect.height == 0 {
        return;
    }

    let left = (rect.x as i64).max(0).min(surface_width as i64) as usize;
    let top = (rect.y as i64).max(0).min(surface_height as i64) as usize;
    let right = (rect.x as i64 + rect.width as i64)
        .max(0)
        .min(surface_width as i64) as usize;
    let bottom = (rect.y as i64 + rect.height as i64)
        .max(0)
        .min(surface_height as i64) as usize;

    for y in top..bottom {
        for x in left..right {
            blend_pixel(surface, surface_width, x, y, rgba);
        }
    }
}

fn blit_texture(
    surface: &mut [u8],
    surface_width: usize,
    surface_height: usize,
    image: &RgbaImage,
    source: Option<Rect>,
    destination: Rect,
    flip_horizontal: bool,
) {
    if destination.width == 0
        || destination.height == 0
        || image.width == 0
        || image.height == 0
    {
        return;
    }

    let source = source.unwrap_or(Rect::new(0, 0, image.width, image.height));
    if source.width == 0 || source.height == 0 {
        return;
    }

    let left = (destination.x as i64)
        .max(0)
        .min(surface_width as i64) as usize;
    let top = (destination.y as i64)
        .max(0)
        .min(surface_height as i64) as usize;
    let right = (destination.x as i64 + destination.width as i64)
        .max(0)
        .min(surface_width as i64) as usize;
    let bottom = (destination.y as i64 + destination.height as i64)
        .max(0)
        .min(surface_height as i64) as usize;

    for y in top..bottom {
        let local_y = y as i64 - destination.y as i64;
        let source_y = source.y as i64
            + (local_y * source.height as i64 / destination.height as i64);
        if source_y < 0 || source_y >= image.height as i64 {
            continue;
        }

        for x in left..right {
            let mut local_x = x as i64 - destination.x as i64;
            if flip_horizontal {
                local_x = destination.width as i64 - 1 - local_x;
            }
            let source_x = source.x as i64
                + (local_x * source.width as i64 / destination.width as i64);
            if source_x < 0 || source_x >= image.width as i64 {
                continue;
            }

            let image_offset =
                (source_y as usize * image.width as usize + source_x as usize) * 4;
            let rgba = [
                image.pixels[image_offset],
                image.pixels[image_offset + 1],
                image.pixels[image_offset + 2],
                image.pixels[image_offset + 3],
            ];
            blend_pixel(surface, surface_width, x, y, rgba);
        }
    }
}

fn blend_pixel(
    surface: &mut [u8],
    surface_width: usize,
    x: usize,
    y: usize,
    rgba: [u8; 4],
) {
    let offset = (y * surface_width + x) * 3;
    let alpha = rgba[3] as u32;
    let inverse_alpha = 255 - alpha;

    // The surface stores BGR8 while Foundation images and draw commands use RGBA8.
    for (channel, source) in [
        (0, rgba[2]),
        (1, rgba[1]),
        (2, rgba[0]),
    ] {
        let destination = surface[offset + channel] as u32;
        surface[offset + channel] =
            ((source as u32 * alpha + destination * inverse_alpha + 127) / 255) as u8;
    }
}

/// Calculate the libctru BGR8 framebuffer byte offset for a physical LCD pixel.
///
/// libctru exposes these CPU framebuffers in portrait memory order. The mapping
/// matches the 90-degree conversion used by the upstream ctru-rs gfx-bitmap sample.
pub(crate) fn portrait_bgr8_offset(
    x: usize,
    y: usize,
    physical_width: usize,
    physical_height: usize,
) -> Option<usize> {
    if x >= physical_width || y >= physical_height {
        return None;
    }

    let memory_x = physical_height.checked_sub(1)?.checked_sub(y)?;
    let pixel_index = x.checked_mul(physical_height)?.checked_add(memory_x)?;
    pixel_index.checked_mul(3)
}

/// Copy row-major physical pixels into a portrait-oriented libctru framebuffer.
pub(crate) fn copy_to_portrait_bgr8(
    physical_pixels: &[u8],
    physical_width: usize,
    physical_height: usize,
    framebuffer: &mut [u8],
) -> Result<(), RuntimeError> {
    let expected_source = physical_width
        .checked_mul(physical_height)
        .and_then(|pixels| pixels.checked_mul(3))
        .ok_or(RuntimeError::InvalidConfig("source surface dimensions overflow"))?;
    let expected_target = expected_source;

    if physical_pixels.len() != expected_source || framebuffer.len() != expected_target {
        return Err(RuntimeError::Host("3DS framebuffer dimensions do not match the logical display".into()));
    }

    for y in 0..physical_height {
        for x in 0..physical_width {
            let source_offset = (y * physical_width + x) * 3;
            let target_offset = portrait_bgr8_offset(x, y, physical_width, physical_height)
                .expect("coordinates are bounded by the surface dimensions");
            framebuffer[target_offset..target_offset + 3]
                .copy_from_slice(&physical_pixels[source_offset..source_offset + 3]);
        }
    }

    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn clear_and_rectangles_render_as_bgr8() {
        let commands = [
            DrawCommand::Clear {
                rgba: [10, 20, 30, 255],
            },
            DrawCommand::Rect {
                rect: Rect::new(1, 0, 1, 2),
                rgba: [200, 100, 50, 255],
            },
        ];
        let pixels = rasterize(2, 2, &commands, &HashMap::new()).unwrap();
        assert_eq!(pixels, vec![
            30, 20, 10, 50, 100, 200,
            30, 20, 10, 50, 100, 200,
        ]);
    }

    #[test]
    fn rectangles_clip_to_the_surface() {
        let commands = [
            DrawCommand::Clear { rgba: [0, 0, 0, 255] },
            DrawCommand::Rect {
                rect: Rect::new(-1, -1, 2, 2),
                rgba: [255, 0, 0, 255],
            },
        ];
        let pixels = rasterize(2, 2, &commands, &HashMap::new()).unwrap();
        assert_eq!(&pixels[0..3], &[0, 0, 255]);
        assert_eq!(&pixels[3..6], &[0, 0, 0]);
    }

    #[test]
    fn texture_blit_supports_alpha_and_horizontal_flip() {
        let image = RgbaImage::new(
            2,
            1,
            vec![
                255, 0, 0, 255,
                0, 255, 0, 255,
            ],
        )
        .unwrap();
        let mut textures = HashMap::new();
        textures.insert(TextureId(1), image);
        let commands = [
            DrawCommand::Clear { rgba: [0, 0, 0, 255] },
            DrawCommand::Texture {
                texture: TextureId(1),
                source: None,
                destination: Rect::new(0, 0, 2, 1),
                flip_horizontal: true,
            },
        ];
        let pixels = rasterize(2, 1, &commands, &textures).unwrap();
        assert_eq!(pixels, vec![0, 255, 0, 0, 0, 255]);
    }

    #[test]
    fn portrait_framebuffer_mapping_covers_all_pixels_once() {
        let mut offsets = Vec::new();
        for y in 0..2 {
            for x in 0..3 {
                offsets.push(portrait_bgr8_offset(x, y, 3, 2).unwrap());
            }
        }
        offsets.sort_unstable();
        offsets.dedup();
        assert_eq!(offsets, vec![0, 3, 6, 9, 12, 15]);
        assert_eq!(portrait_bgr8_offset(3, 0, 3, 2), None);
    }

    #[test]
    fn portrait_copy_rotates_physical_rows_into_memory_order() {
        // Physical surface is 3x2; each pixel is identified by a distinct marker.
        let source = [
            1, 0, 0, 2, 0, 0, 3, 0, 0,
            4, 0, 0, 5, 0, 0, 6, 0, 0,
        ];
        let mut target = [0_u8; 18];
        copy_to_portrait_bgr8(&source, 3, 2, &mut target).unwrap();

        // A 90-degree clockwise portrait transform, in row-major framebuffer order.
        assert_eq!(target, [
            4, 0, 0, 1, 0, 0,
            5, 0, 0, 2, 0, 0,
            6, 0, 0, 3, 0, 0,
        ]);
    }
}
