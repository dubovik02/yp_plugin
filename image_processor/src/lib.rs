use std::{ffi::CString, fs::File, io::{BufReader, Read}};

use libloading::{Symbol, Library};

use crate::error::ClientError;

pub mod error;
pub mod plugin_loader;

pub struct ImagePluginInterface<'a> {
    pub process_image: Symbol<'a, extern "C" fn(
        width: u32,
        height: u32,
        rgba_data: *mut u8,
        params: *const i8) 
    -> (),>
}

pub struct Plugin {
    plugin: Library,
}

impl Plugin {
    pub fn new(filename: &str) -> Result<Self, libloading::Error> {
        Ok(Plugin {
            plugin: unsafe { Library::new(filename) }?,
        })
    }
    
    pub fn interface(&self) -> Result<ImagePluginInterface<'_>, libloading::Error> {
        Ok(ImagePluginInterface {
            // UNSAFE! Подгрузка функцию из dll по символу `process_image`
            process_image: unsafe { self.plugin.get("process_image") }?,
        })
    }
}


pub fn get_params(file_path: &str) -> Result<CString, ClientError> {

    let file = File::open(file_path)?;
    let mut reader = BufReader::new(file);
    let mut result = String::new();
    reader.read_to_string(&mut result)?;
    let result = CString::new(result)?;

    Ok(result)
}