use serde::{Deserialize, Serialize};

#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecognizeRequest {
    pub bytes: Vec<u8>,
    pub languages: Option<Vec<String>>,
    pub orientation: Option<u32>,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct OCRPoint {
    pub x: f64,
    pub y: f64,
}

#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct OCRItem {
    pub text: String,
    pub top_left: OCRPoint,
    pub top_right: OCRPoint,
    pub bottom_right: OCRPoint,
    pub bottom_left: OCRPoint,
}

#[derive(Debug, Clone, Default, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RecognizeResponse {
    pub results: Vec<OCRItem>,
}
