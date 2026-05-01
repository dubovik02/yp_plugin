use std::{env::consts::DLL_SUFFIX, path::PathBuf};

use clap::{Parser};
use image::{ImageFormat, ImageReader};
use image_processor::{error::ClientError, get_params, plugin_loader::PluginLoder};

#[derive(Parser)]
#[command(name = "yp_plugin", about = "Pictures plugins CLI", version)]
struct CliParams {
    /// Input file path
    #[arg(long)]
    input: String,
    /// Output filepath
    #[arg(long)]
    output: String,
    /// Plugin name
    #[arg(long)]
    plugin: String,
    /// Plugin params
    #[arg(long)]
    params: String,
    /// Plagin dir
    #[arg(long, default_value = "./target/debug")]
    plugin_path: PathBuf
}

fn main() -> Result<(), ClientError> {

    let cli = CliParams::parse();

    let img = ImageReader::open(cli.input.clone())?.decode()?;
    let mut img_rgba8 = img.to_rgba8();
    let img_dimensions = img_rgba8.dimensions();
    let raw_pixels: &mut [u8] = &mut *&mut img_rgba8;

    let c_params_str = get_params(&cli.params)?;

    println!("File: {}", cli.input.clone());
    println!("Dimensions: {:?}", img_dimensions);
    println!("Load library: {:?}", cli.plugin.clone());
    
    let mut plugin_path = cli.plugin_path;
    let libname = cli.plugin;

    plugin_path.push(format!("{}{}", libname, DLL_SUFFIX));

    println!("Plugin path: {:?}", plugin_path);

    unsafe {
        let loader = PluginLoder::new();
        let plugin = loader.load_library(plugin_path.as_path())?;
        let plugin = plugin.interface()?;
        (plugin.process_image)(img_dimensions.0, img_dimensions.1, raw_pixels.as_mut_ptr(), c_params_str.as_ptr());
    };

    img_rgba8.save_with_format(cli.output, ImageFormat::Png)?;

    Ok(())

}
