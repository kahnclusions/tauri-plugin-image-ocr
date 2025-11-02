use serde::de::DeserializeOwned;
use tauri::{plugin::PluginApi, AppHandle, Runtime};

use crate::models::*;

pub fn init<R: Runtime, C: DeserializeOwned>(
    app: &AppHandle<R>,
    _api: PluginApi<R, C>,
) -> crate::Result<ImageOcr<R>> {
    Ok(ImageOcr(app.clone()))
}

/// Access to the image-ocr APIs.
pub struct ImageOcr<R: Runtime>(AppHandle<R>);

impl<R: Runtime> ImageOcr<R> {
    pub fn recognize(&self, payload: RecognizeRequest) -> crate::Result<RecognizeResponse> {
        Ok(RecognizeResponse {
            results: Vec::new(),
        })
    }
}
