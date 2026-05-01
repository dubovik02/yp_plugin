use std::path::{Path};

use crate::Plugin;

pub struct PluginLoder {

}

impl Default for PluginLoder {
    fn default() -> Self {
        Self::new()
    }
}

impl PluginLoder {

    pub fn new() -> Self {
        Self {  }
    }

    pub unsafe fn load_library(&self, plugin_path: &Path) -> Result<Plugin, libloading::Error> {
        let plugin = unsafe { Plugin::new(plugin_path) }?;
        Ok(plugin)
    }
}