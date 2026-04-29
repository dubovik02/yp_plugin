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
    plugin_path: String,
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
    
    let plugin_path = format!("{}/{}.{}", cli.plugin_path, cli.plugin, "dll");
    println!("Plugin path: {}", plugin_path);

    let loader = PluginLoder::new();
    let plugin = loader.load_library(plugin_path.as_str())?;
    let plugin = plugin.interface()?;
    (plugin.process_image)(img_dimensions.0, img_dimensions.1, raw_pixels.as_mut_ptr(), c_params_str.as_ptr());

    img_rgba8.save_with_format(cli.output, ImageFormat::Png)?;

    Ok(())

}
