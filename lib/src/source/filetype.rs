use std::path::Path;

#[derive(Debug, Default)]
pub enum FileType {
    Kml,
    Gpx,
    GeoJson,
    Eaf,
    Gpkg,
    Csv,
    #[default]
    None,
}

impl From<&str> for FileType {
    fn from(value: &str) -> Self {
        match value.to_lowercase().as_str() {
            "kml" => Self::Kml,
            "gpx" => Self::Gpx,
            "json" | "geojson" => Self::GeoJson,
            "elan" | "eaf" => Self::Eaf,
            "geopackage" | "gpkg" => Self::Gpkg,
            "tsv" | "csv" => Self::Csv,
            _ => Self::None
        }
    }
}

impl From<Option<&str>> for FileType {
    fn from(value: Option<&str>) -> Self {
        match value {
            Some(s) => Self::from(s),
            None => Self::None,
        }
    }
}

impl From<&Path> for FileType {
    fn from(value: &Path) -> Self {
        match value.extension() {
            Some(s) => Self::from(s.to_str()),
            None => Self::None,
        }
    }
}

impl FileType {
    pub fn to_static_str(&self) -> &'static str {
        match self {
            FileType::Kml => "KML",
            FileType::Gpx => "GPX",
            FileType::GeoJson => "GeoJSON",
            FileType::Eaf => "EAF",
            FileType::Gpkg => "Gpkg",
            FileType::Csv => "CSV",
            FileType::None => "None",
        }
    }

    pub fn extension(&self) -> &'static str {
        match self {
            FileType::Kml => "kml",
            FileType::Gpx => "gpx",
            FileType::GeoJson => "geojson",
            FileType::Eaf => "eaf",
            FileType::Gpkg => "gpkg",
            FileType::Csv => "csv",
            FileType::None => "",
        }
    }
}
