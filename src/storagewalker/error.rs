use crate::ErrorNM;

#[derive(Debug, PartialEq, Eq, strum_macros::Display)]
pub enum ErrorSW {
    #[strum(to_string="ErrorNM({0})")]
    ErrorNM(ErrorNM),
    UpHead,
    UnknownDir,
    InvalidObject,
}

impl From<ErrorNM> for ErrorSW {
    fn from(value: ErrorNM) -> Self {
        ErrorSW::ErrorNM(value)
    }
}
