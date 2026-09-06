use gpmf_rs::Gpmf;

use crate::{GeoElanError, Source, source::file::SourceFile};

#[derive(Debug, Default)]
pub enum Telemetry {
    GoPro(Gpmf),
    Insta(insta_rs::Telemetry),
    #[default]
    None,
}

impl Telemetry {
    pub fn from_file(file: SourceFile) -> Result<Telemetry, GeoElanError> {
        file.telemetry()
    }
}
