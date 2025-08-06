use serde::Serialize;

use crate::diagnostics::diagnostics::Diagnostic;

#[derive(Serialize)]
pub struct ParsiphaeJson {
    pub errors: Vec<Diagnostic>,
    pub warnings: Vec<JsonWarning>,
}

#[derive(Serialize)]
pub struct JsonError {
    pub message: String,
    pub start: usize,
    pub end: usize,
    pub file_id: usize,
}

#[derive(Serialize)]
pub struct JsonWarning {
    pub message: String,
    pub start: usize,
    pub end: usize,
}
