use tauri::{
    plugin::{Builder, TauriPlugin},
    Manager, Runtime,
};

pub use models::*;

#[cfg(desktop)]
mod desktop;
#[cfg(mobile)]
mod mobile;

mod commands;
mod error;
mod models;

pub use error::{Error, Result};

#[cfg(desktop)]
use desktop::ImageOcr;
#[cfg(mobile)]
use mobile::ImageOcr;

/// Extensions to [`tauri::App`], [`tauri::AppHandle`] and [`tauri::Window`] to access the image-ocr APIs.
pub trait ImageOcrExt<R: Runtime> {
    fn image_ocr(&self) -> &ImageOcr<R>;
}

impl<R: Runtime, T: Manager<R>> crate::ImageOcrExt<R> for T {
    fn image_ocr(&self) -> &ImageOcr<R> {
        self.state::<ImageOcr<R>>().inner()
    }
}

/// Initializes the plugin.
pub fn init<R: Runtime>() -> TauriPlugin<R> {
    Builder::new("image-ocr")
        .invoke_handler(tauri::generate_handler![commands::recognize])
        .setup(|app, api| {
            #[cfg(mobile)]
            let image_ocr = mobile::init(app, api)?;
            #[cfg(desktop)]
            let image_ocr = desktop::init(app, api)?;
            app.manage(image_ocr);
            Ok(())
        })
        .build()
}

pub async fn recognize<R: Runtime>(
    app: &tauri::AppHandle<R>,
    bytes: Vec<u8>,
    languages: Option<Vec<String>>,
    orientation: Option<u32>,
) -> Result<RecognizeResponse> {
    let res = app.image_ocr().recognize(RecognizeRequest {
        bytes,
        languages,
        orientation,
    });
    res
}
