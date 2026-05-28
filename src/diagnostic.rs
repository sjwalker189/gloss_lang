use crate::location::Location;

pub struct Diagnostic {
    pub message: String,
    pub start: Location,
    pub end: Location,
}
