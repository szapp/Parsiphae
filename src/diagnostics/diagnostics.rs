use crate::file::{self, db::FileId, FileDb};
use codespan_reporting::diagnostic::Label as LabelReporting;
use codespan_reporting::files::Files;
use serde::Serialize;

#[derive(Serialize)]
pub struct Diagnostic {
    pub message: String,
    pub code: String,
    pub labels: Vec<Label>,
}

#[derive(Serialize)]
pub struct Label {
    pub file_id: FileId,
    pub span: (usize, usize),
    // pub line: (usize, usize),
    // pub column: (usize, usize),
    pub message: String,
    pub primary: bool,
}

impl Label {
    pub fn new(file_db: &FileDb, file_id: usize, span: (usize, usize), message: String, primary: bool) -> Self {
        let line_start: usize = Files::line_index(file_db, file_id, span.0).unwrap();
        let col_start: usize = Files::column_number(file_db, file_id, line_start, span.0).unwrap();
        let line_end: usize = Files::line_index(file_db, file_id, span.1).unwrap();
        let col_end: usize = Files::column_number(file_db, file_id, line_end, span.1).unwrap();

        Label {
            file_id,
            span,
            // line: (line_start+1, line_end+1),
            // column: (col_start, col_end),
            message,
            primary,
        }
    }

    pub fn to_report(self) -> LabelReporting<FileId> {
        if self.primary {
            LabelReporting::primary(self.file_id, self.span.0..self.span.1)
        } else {
            LabelReporting::secondary(self.file_id, self.span.0..self.span.1)
        }
        .with_message(self.message)
    }
}
