use clap::Parser;
use image::ImageReader;
use std::path::PathBuf;

use smoother_core::{run, Params};

#[derive(Parser, Debug)]
#[command(
    name = "olm-smoother",
    version,
    about = "Apply OLM Smoother to a PNG image"
)]
struct Args {
    /// Input PNG image
    input: PathBuf,

    /// Output PNG image
    output: PathBuf,

    /// Smoothness (0.0�1.0)
    #[arg(long, default_value_t = 1.0)]
    smoothness: f32,

    /// Extra smoothing (0.0�1.0)
    #[arg(long, default_value_t = 0.0)]
    extra: f32,

    /// Smoothing range (0.0�1.0)
    #[arg(long, default_value_t = 0.02)]
    range: f32,

    /// Colour key in R,G,B format (0�255). Supplying this enables the colour key.
    #[arg(long, value_name = "R,G,B")]
    key_color: Option<String>,

    /// Invert the colour key
    #[arg(long)]
    key_invert: bool,
}

fn parse_key_color(value: &str) -> Result<[f32; 3], String> {
    let components: Vec<&str> = value.split(',').collect();

    if components.len() != 3 {
        return Err("Colour must be specified as R,G,B".to_string());
    }

    let mut rgb = [0.0; 3];

    for (i, component) in components.iter().enumerate() {
        let value: u8 = component
            .trim()
            .parse()
            .map_err(|_| "Colour components must be integers from 0 to 255")?;

        rgb[i] = value as f32 / 255.0;
    }

    Ok(rgb)
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    for (name, value) in [
        ("smoothness", args.smoothness),
        ("extra", args.extra),
        ("range", args.range),
    ] {
        if !value.is_finite() || !(0.0..=1.0).contains(&value) {
            return Err(format!("{name} must be between 0.0 and 1.0").into());
        }
    }

    let key_color = match &args.key_color {
        Some(value) => parse_key_color(value)?,
        None => [1.0, 1.0, 1.0],
    };

    let params = Params {
        version: 1,
        smoothness: args.smoothness,
        extra: args.extra,
        range: args.range,
        key_enabled: args.key_color.is_some(),
        key_color,
        key_invert: args.key_invert,
        gamma_mode: 0,
        gamma: 2.4,
        gamma_colors: Vec::new(),
    };

    println!("Loading: {}", args.input.display());

    let image = ImageReader::open(&args.input)?.decode()?.to_rgba8();

    let (width, height) = image.dimensions();

    println!("Image size: {} x {}", width, height);

    let mut pixels: Vec<[f32; 4]> = image
        .pixels()
        .map(|pixel| {
            let r = pixel[0] as f32 / 255.0;
            let g = pixel[1] as f32 / 255.0;
            let b = pixel[2] as f32 / 255.0;
            let a = pixel[3] as f32 / 255.0;

            [r * a, g * a, b * a, a]
        })
        .collect();

    println!("Applying OLM Smoother...");

    run(
        &mut pixels,
        width as usize,
        height as usize,
        &params,
    )
    .map_err(|e| format!("Smoothing failed: {e}"))?;

    let mut output = image;

    for (pixel, output_pixel) in pixels.iter().zip(output.pixels_mut()) {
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

        output_pixel[0] = (r * 255.0).round() as u8;
        output_pixel[1] = (g * 255.0).round() as u8;
        output_pixel[2] = (b * 255.0).round() as u8;
        output_pixel[3] = (a * 255.0).round() as u8;
    }

    println!("Saving: {}", args.output.display());

    output.save(&args.output)?;

    println!("Done.");

    Ok(())
}
