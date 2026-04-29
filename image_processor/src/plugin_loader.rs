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

    pub fn load_library(&self, plugin_path: &str) -> Result<Plugin, libloading::Error> {
        let plugin = Plugin::new(&plugin_path)?;
        Ok(plugin)
    }
}