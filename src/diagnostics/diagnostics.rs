use crate::file::db::FileId;
use crate::file::FileDb;
use codespan_reporting::diagnostic::Label as LabelReporting;
use codespan_reporting::files::Files;
use derive_builder::{Builder, UninitializedFieldError};

#[derive(Builder, Clone)]
#[builder(pattern = "owned", setter(into))]
pub struct Diagnostic {
    pub message: String,
    pub code: String,
    #[builder(setter(each(name = "label")))]
    pub labels: Vec<Label>,
}

#[derive(Builder, Clone)]
#[builder(build_fn(skip))]
pub struct Label {
    pub file_id: FileId,
    pub span: (usize, usize),
    pub lines: (usize, usize),
    pub cols: (usize, usize),
    pub message: String,
    pub primary: bool,
}

impl LabelBuilder {
    fn build(&self, file_db: &FileDb) -> Result<Label, LabelBuilderError> {
        let file_id = Clone::clone(self.file_id
            .as_ref()
            .ok_or(LabelBuilderError::from(UninitializedFieldError::new("file_id")))?);
        let span = Clone::clone(self.span
            .as_ref()
            .ok_or(LabelBuilderError::from(UninitializedFieldError::new("span")))?);

        // Calculate the line and column numbers for the start and end of the span
        let line_start: usize = Files::line_index(file_db, file_id, span.0).unwrap();
        let col_start: usize = Files::column_number(file_db, file_id, line_start, span.0).unwrap();
        let line_end: usize = Files::line_index(file_db, file_id, span.1).unwrap();
        let col_end: usize = Files::column_number(file_db, file_id, line_end, span.1).unwrap();

        Ok(Label {
            file_id,
            span,
            lines: (line_start, line_end),
            cols: (col_start, col_end),
            message: Clone::clone(self.message
                .as_ref()
                .ok_or(LabelBuilderError::from(UninitializedFieldError::new("message")))?),
            primary: Clone::clone(self.primary
                .as_ref()
                .ok_or(LabelBuilderError::from(UninitializedFieldError::new("primary")))?),
        })
    }
}

impl Label {
    pub fn to_report(self) -> LabelReporting<FileId> {
        if self.primary {
            LabelReporting::primary(self.file_id, self.span.0..self.span.1)
        } else {
            LabelReporting::secondary(self.file_id, self.span.0..self.span.1)
        }
        .with_message(self.message)
    }
}
