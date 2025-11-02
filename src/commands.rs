use tauri::{command, AppHandle, Runtime};

use crate::models::*;
use crate::ImageOcrExt;
use crate::Result;

#[command]
pub(crate) async fn recognize<R: Runtime>(
    app: AppHandle<R>,
    payload: RecognizeRequest,
) -> Result<RecognizeResponse> {
    app.image_ocr().recognize(payload)
}
