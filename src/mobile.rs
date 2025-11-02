use serde::de::DeserializeOwned;
use tauri::{
    plugin::{PluginApi, PluginHandle},
    AppHandle, Runtime,
};

use crate::models::*;

#[cfg(target_os = "ios")]
tauri::ios_plugin_binding!(init_plugin_image_ocr);

// initializes the Kotlin or Swift plugin classes
pub fn init<R: Runtime, C: DeserializeOwned>(
    _app: &AppHandle<R>,
    api: PluginApi<R, C>,
) -> crate::Result<ImageOcr<R>> {
    #[cfg(target_os = "android")]
    let handle = api.register_android_plugin("", "ImageOcrPlugin")?;
    #[cfg(target_os = "ios")]
    let handle = api.register_ios_plugin(init_plugin_image_ocr)?;
    Ok(ImageOcr(handle))
}

/// Access to the image-ocr APIs.
pub struct ImageOcr<R: Runtime>(PluginHandle<R>);

impl<R: Runtime> ImageOcr<R> {
    pub fn recognize(&self, payload: RecognizeRequest) -> crate::Result<RecognizeResponse> {
        let results: Vec<OCRItem> = self.0.run_mobile_plugin("recognize", payload)?;
        Ok(RecognizeResponse { results })
    }
}
