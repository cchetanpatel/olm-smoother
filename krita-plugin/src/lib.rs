

use smoother_core::Params;
use std::panic::{catch_unwind, AssertUnwindSafe};

/// Apply OLM Smoother to an 8-bit BGRA image.
///
/// Input/output:
/// - BGRA byte order
/// - Straight alpha
/// - 8 bits per channel
///
/// The smoother internally works with premultiplied RGBA floats.
///
/// Returns:
///  0  = success
/// -1  = null data pointer
/// -2  = invalid dimensions or buffer size
/// -3  = invalid parameters
/// -4  = smoother processing error
/// -5  = panic caught
#[unsafe(no_mangle)]
pub unsafe extern "C" fn olm_smooth_bgra(
    data: *mut u8,
    width: usize,
    height: usize,
    version: u8,
    smoothness: f32,
    extra: f32,
    range: f32,
    key_enabled: u8,
    key_color: *const f32,
    key_invert: u8,
    gamma_mode: u8,
    gamma: f32,
    gamma_colors: *const f32,
    gamma_color_count: usize,
) -> i32 {
    if data.is_null() {
        return -1;
    }

    let pixel_count = match width.checked_mul(height) {
        Some(n) if n > 0 => n,
        _ => return -2,
    };

    let byte_count = match pixel_count.checked_mul(4) {
        Some(n) => n,
        None => return -2,
    };

    if version > 2
        || gamma_mode > 2
        || key_enabled > 1
        || key_invert > 1
        || gamma_color_count > 5
    {
        return -3;
    }

    if !smoothness.is_finite()
        || !(0.0..=1.0).contains(&smoothness)
        || !extra.is_finite()
        || !(0.0..=1.0).contains(&extra)
        || !range.is_finite()
        || !(0.0..=1.0).contains(&range)
        || !gamma.is_finite()
        || !(1.0..=2.4).contains(&gamma)
    {
        return -3;
    }

    if key_color.is_null() {
        return -3;
    }

    if gamma_color_count > 0 && gamma_colors.is_null() {
        return -3;
    }

    let result = catch_unwind(AssertUnwindSafe(|| {
        // Read the key colour.
        let key = unsafe {
            std::slice::from_raw_parts(key_color, 3)
        };

        let key_rgb = [key[0], key[1], key[2]];

        if key_rgb.iter().any(|v| !v.is_finite() || !(0.0..=1.0).contains(v)) {
            return -3;
        }

        // Read gamma colours as packed RGB triples.
        let mut gamma_rgb = Vec::with_capacity(gamma_color_count);

        if gamma_color_count > 0 {
            let colours = unsafe {
                std::slice::from_raw_parts(
                    gamma_colors,
                    gamma_color_count * 3,
                )
            };

            for colour in colours.chunks_exact(3) {
                if colour.iter().any(|v| !v.is_finite() || !(0.0..=1.0).contains(v)) {
                    return -3;
                }

                gamma_rgb.push([colour[0], colour[1], colour[2]]);
            }
        }

        let params = Params {
            version,
            smoothness,
            extra,
            range,
            key_enabled: key_enabled != 0,
            key_color: key_rgb,
            key_invert: key_invert != 0,
            gamma_mode,
            gamma,
            gamma_colors: gamma_rgb,
        };

        // Access the original BGRA buffer.
        let bytes = unsafe {
            std::slice::from_raw_parts_mut(data, byte_count)
        };

        // Convert BGRA bytes into premultiplied RGBA floats.
        let mut pixels = Vec::<[f32; 4]>::new();

        if pixels.try_reserve_exact(pixel_count).is_err() {
            return -5;
        }

        for pixel in bytes.chunks_exact(4) {
            let b = pixel[0] as f32 / 255.0;
            let g = pixel[1] as f32 / 255.0;
            let r = pixel[2] as f32 / 255.0;
            let a = pixel[3] as f32 / 255.0;

            pixels.push([
                r * a,
                g * a,
                b * a,
                a,
            ]);
        }

        // Run the smoother.
        if smoother_core::run(&mut pixels, width, height, &params).is_err() {
            return -4;
        }

        // Convert premultiplied RGBA floats back to straight BGRA bytes.
        for (pixel, output) in pixels.iter().zip(bytes.chunks_exact_mut(4)) {
            let a = pixel[3].clamp(0.0, 1.0);

            let (r, g, b) = if a > 0.0 {
                (
                    (pixel[0] / a).clamp(0.0, 1.0),
                    (pixel[1] / a).clamp(0.0, 1.0),
                    (pixel[2] / a).clamp(0.0, 1.0),
                )
            } else {
                (0.0, 0.0, 0.0)
            };

            output[0] = (b * 255.0).round() as u8;
            output[1] = (g * 255.0).round() as u8;
            output[2] = (r * 255.0).round() as u8;
            output[3] = (a * 255.0).round() as u8;
        }

        0
    }));

    match result {
        Ok(code) => code,
        Err(_) => -5,
    }
}
