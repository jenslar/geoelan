//! File/path related functions, including filtering data on recording session (Garmin VIRB).

use std::ffi::{OsStr, OsString};
use std::fs::File;
use std::io::{stdin, stdout, Write};
use std::path::{Path, PathBuf};
use std::range::RangeInclusive;
use log::info;
use regex::Regex;
use time::{Duration, OffsetDateTime, PrimitiveDateTime};
use walkdir::WalkDir;

use crate::GeoElanError;

/// All valid file extensions.
pub const ALL_EXT: &[&'static str] = &[
    "mp4", "MP4",
    "lrv", "LRV",
    "glv", "GLV",
    "insv", "INSV",
    "fit", "FIT",
    "gpmf", "GPMF",
    "eaf", "EAF"
];
/// All valid video extensions.
pub const VIDEO_EXT: &[&'static str] = &[
    "mp4", "MP4",
    "lrv", "LRV",
    // "glv", "GLV",
    "insv", "INSV"
];
/// All valid GoPro Hero extensions.
pub const GOPRO_EXT: &[&'static str] = &[
    "mp4", "MP4",
    "lrv", "LRV",
];
/// All valid Insta360 X-series extensions.
pub const INSTA_EXT: &[&'static str] = &[
    "insv", "INSV",
    "lrv", "LRV",
];
/// All valid VIRB extensions.
pub const VIRB_EXT: &[&'static str] = &[
    "mp4", "MP4",
    "glv", "GLV",
];
/// All valid telemetry extensions:
/// - GoPro: `gpmf` is just raw samples extracted from GoPro MP4-track "GoPro MET").
/// - Garmin: FIT is Garmins telemetry format. Stored separately from MP4-files for VIRB cameras.
pub const TELEMETRY_EXT: &[&'static str] = &["fit", "FIT", "gpmf", "GPMF"];
/// Valid ELAN extensions.
pub const ELAN_EXT: &[&'static str] = &["eaf", "EAF"];
pub const GPKG_EXT: &[&'static str] = &["gpkg", "GPKG", "geopackage", "GEOPACKAGE"];

/// Used for any confirmation for the CLI version, e.g. overwrite file.
pub fn confirm(message: &str) -> std::io::Result<bool> {
    loop {
        info!("{} (y/n): ", message); // needs println not log::info since user input is required?
        stdout().flush()?;
        let mut overwrite = String::new();
        let _ = stdin().read_line(&mut overwrite)?;

        return match overwrite.to_lowercase().trim() {
            "y" | "yes" => Ok(true),
            "n" | "no" => Ok(false),
            _ => {
                info!("Enter y/yes or n/no");
                continue;
            }
        };
    }
}

/// Write file with user confirmation if path exists.
pub fn writefile(
    content: &[u8],
    path: &Path,
    overwrite: bool,
) -> std::io::Result<bool> {
    let write = if path.exists() && overwrite == false {
        confirm(&format!("{} already exists. Overwrite?", path.display()))?
    } else {
        true
    };
    if write {
        let mut outfile = File::create(&path)?;
        outfile.write_all(content)?;
    }

    Ok(write)
}

/// Check if `path` has file extension `ext`.
/// Normalising is not done, e.g. does not lower case
/// extensions before comparing.
pub fn has_extension(path: &Path, ext: &str) -> bool {
    path.extension().map(|e| e.as_encoded_bytes() == ext.as_bytes()).unwrap_or(false)
    // path.extension().map(|e| e == OsStr::new(ext)).unwrap_or(false)
}

/// Check if `path` has any of the file extensions in `exts`.
/// Normalising is not done, e.g. does not lower case
/// extensions before comparing.
pub fn has_extension_any(path: &Path, exts: &[&str]) -> bool {
    exts.iter().any(|ext| has_extension(path, ext))
}

pub fn filestem_as_str(path: &Path) -> Option<&str> {
    path.file_stem()
        .and_then(|s| s.to_str())
}

pub fn filename_as_str(path: &Path) -> Option<&str> {
    path.file_name()
        .and_then(|s| s.to_str())
}

/// Returns filenames as str and optionally truncates
/// at specified `truncate` value.
/// Suffix only applies to truncated filenames (e.g. adding '...').
pub fn filename_truncate(
    path: &Path,
    truncate: Option<usize>,
    suffix: Option<&str>
) -> Option<String> {
    let name = path.file_name()
        .and_then(|s| s.to_str())?;
    if let Some(n) = truncate && let Some((i, _)) = name.char_indices().nth(n) {
        Some(format!("{}{}", &name[..i], suffix.unwrap_or_default()))
    } else {
        Some(name.to_string())
    }
}

/// Adds pre/suffix, to existing file stem or changes extension of path and returns the new path.
/// Returns path untouched if no file stem can be extracted.
// !!! TODO change to return option in order to avoid overwriting existing files
pub fn affix_file_name(
    path: &Path,
    prefix: Option<&str>,
    suffix: Option<&str>,
    extension: Option<&str>,
    substitute_space: Option<&str>
) -> PathBuf {
    let prefix = prefix.unwrap_or("");
    let suffix = suffix.unwrap_or("");

    let affixed_path = match path.file_stem().and_then(|s| s.to_str()) {
        Some(stem) => {
            let mut file_name = format!("{prefix}{stem}{suffix}");
            if let Some(c) = substitute_space {
                file_name = file_name.replace(" ", c);
            }
            path.with_file_name(file_name)
        },
        None => path.to_owned(),
    };

    // Set specified extension, or ensure return path has the same file ext as inpath
    if let Some(ext) = extension {
        return affixed_path.with_extension(ext);
    } else if let Some(ext) = path.extension() {
        return affixed_path.with_extension(ext);
    }

    affixed_path
}

pub fn filename_startswith(path: &Path, pattern: &str) -> bool {
    path.file_name()
        .map(|f| f.as_encoded_bytes().starts_with(pattern.as_bytes()))
        .unwrap_or(false)
}

/// Returns an iterator over file paths with specified extensions.
/// Skips results that raises errors.
pub fn paths<'a>(
    dir: &Path,
    extensions: &'a [&str]
) -> impl Iterator<Item = PathBuf> {
    WalkDir::new(dir)
        .into_iter()
        .filter_map(|result| {
            let path = result.ok()?.path().to_path_buf();
            if has_extension_any(&path, extensions) {
                Some(path)
            } else {
                None
            }
        })
}

pub enum Units {
    Bytes(u64),
    Kilo(f64),
    Mega(f64),
    Giga(f64),
    Tera(f64),
}

impl From<u64> for Units {
    fn from(value: u64) -> Self {
        match value as f64 {
            _z @ ..1e3 => Self::Bytes(value),
            z @ 1e3..1e6 => Self::Kilo(z / 1e3),
            z @ 1e6..1e9 => Self::Mega(z / 1e6),
            z @ 1e9..1e12 => Self::Giga(z / 1e9),
            z @ 1e12..1e15 => Self::Tera(z / 1e12),
            z => Self::Tera(z / 1e12),
        }
    }
}

impl From<usize> for Units {
    fn from(value: usize) -> Self {
        match value as f64 {
            _z @ ..1e3 => Self::Bytes(value as u64),
            z @ 1e3..1e6 => Self::Kilo(z / 1e3),
            z @ 1e6..1e9 => Self::Mega(z / 1e6),
            z @ 1e9..1e12 => Self::Giga(z / 1e9),
            z @ 1e12..1e15 => Self::Tera(z / 1e12),
            z => Self::Tera(z / 1e12),
        }
    }
}

impl std::fmt::Display for Units {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Units::Bytes(n) => write!(f, "{n} bytes"),
            Units::Kilo(fl) => write!(f, "{fl:.2}KB", ),
            Units::Mega(fl) => write!(f, "{fl:.2}MB", ),
            Units::Giga(fl) => write!(f, "{fl:.2}GB", ),
            Units::Tera(fl) => write!(f, "{fl:.2}TB", ),
        }
    }
}

impl Units {
    pub fn bytes(&self) -> u64 {
        match self {
            Units::Bytes(n) => *n,
            Units::Kilo(f) => (f * 1e3 as f64) as u64,
            Units::Mega(f) => (f * 1e6 as f64) as u64,
            Units::Giga(f) => (f * 1e9 as f64) as u64,
            Units::Tera(f) => (f * 1e12 as f64) as u64,
        }
    }
}

/// Replaces non-ASCII and whitespace with specified `char` for each,
/// truncates to specified `len`, and removes anything captured by `regex`. Trims leading and trailing whitespace,
/// after truncation, meaning the string may be shorter than the specified `len`.
/// If no optional value is specified, a copy of `value` is returned untouched.
/// - `ascii`: character to substitute non-ASCII character
/// - `whitespace`: character to substitute whitespace character
/// - `regex`: regular expression pattern to remove
/// - `len`: maximum character length of output string
pub fn process_string(
    value: &str,
    ascii: Option<&char>,
    whitespace: Option<&char>,
    regex: Option<&Regex>,
    len: Option<usize>,
) -> String {
    // Truncate
    let mut string = match len {
        Some(l) => value
            .chars()
            .enumerate()
            .filter(|(i, _)| &l > i)
            .map(|(_, c)| c)
            .collect(),
        None => value.to_owned(),
    };

    // Remove regex captures
    if let Some(rx) = regex {
        string = rx.replace_all(&string, "").to_string()
    }

    // Replace ascii, whitespace.
    // Whitespace as specified in https://www.unicode.org/reports/tr44/
    match (ascii, whitespace) {
        (Some(a), Some(w)) => string
            .trim()
            .replace(|c: char| c.is_whitespace(), &w.to_string())
            .replace(|c: char| !c.is_ascii(), &a.to_string()),
        (Some(a), None) => string
            .trim()
            .replace(|c: char| !c.is_ascii(), &a.to_string()),
        (None, Some(w)) => string
            .trim()
            .replace(|c: char| c.is_whitespace(), &w.to_string()),
        _ => string.to_owned(),
    }
}

// Clap, arg parser callback. Ensure vertices is a value between 3-255
pub fn kml_vertices_valid(v: &str) -> Result<u8, String> {
    let vert: u8 = v.parse()
        .map_err(|e| format!("'{v}' must be a number between 0 - 255: {e}"))?;
    let range = RangeInclusive::from(3_u8..=255_u8);
    match range.contains(&vert) {
        true => Ok(vert),
        false => Err(format!("'{v}' must be a number between 3 - 255")),
    }
}

// Clap, arg parser callback. Ensure satellite lock level is 0, 2, 3.
pub fn gps_lock_level_valid(v: &str) -> Result<u32, String> {
    let vert: u32 = v.parse()
        .map_err(|e| format!("'{v}' must be a number between 0 - 4,294,967,295: {e}"))?;
    match vert {
        0 | 2 | 3 => Ok(vert),
        _ => Err(format!("'{v}' must be one of 0, 2, 3.")),
    }
}

/// String representation for datetime objects.
pub fn primitivedatetime_to_string(datetime: &PrimitiveDateTime, delimiter: Option<char>) -> Result<String, GeoElanError> {
    // PrimitiveDateTime::to_string(&self.datetime) // sufficient?
    let format_str = format!("[year]-[month]-[day]{}[hour]:[minute]:[second]", delimiter.unwrap_or('T'));
    let format = time::format_description::parse(&format_str)
        .map_err(|e| GeoElanError::TimeError(e.into()))?;
    datetime.format(&format)
        .map_err(|e| GeoElanError::TimeError(e.into()))
}

/// String representation for datetime objects.
/// Note that utc offset won't be used, since GoPro does not log this.
pub fn offsetdatetime_to_string(datetime: &OffsetDateTime, delimiter: Option<char>) -> Result<String, GeoElanError> {
    // PrimitiveDateTime::to_string(&self.datetime) // sufficient?
    let format_str = format!("[year]-[month]-[day]{}[hour]:[minute]:[second]", delimiter.unwrap_or('T'));
    let format = time::format_description::parse(&format_str)
        .map_err(|e| GeoElanError::TimeError(e.into()))?;
    datetime.format(&format)
        .map_err(|e| GeoElanError::TimeError(e.into()))
}

/// Parse datetime string with the form 2023-01-25 12:15:45.399 to `OffsetDateTime`.
/// `delimiter` defaults to single whitespace if not set, since this is what the text
/// representation in a "geo-tier" in ELAN looks like.
pub fn offsetdatetime_from_string(datetime_str: &str, delimiter: Option<char>) -> Result<OffsetDateTime, GeoElanError> {
    // PrimitiveDateTime::to_string(&self.datetime) // sufficient?
    let format_str = format!("[year]-[month]-[day]{}[hour]:[minute]:[second]", delimiter.unwrap_or(' '));
    let format = time::format_description::parse(&format_str)
        .map_err(|e| GeoElanError::TimeError(e.into()))?;
    let pdt = PrimitiveDateTime::parse(datetime_str, &format)
        .map_err(|e| GeoElanError::TimeError(e.into()))?;
    Ok(pdt.assume_utc())
}

pub fn duration2milliseconds(duration: Duration) -> i64 {
    (duration.as_seconds_f64() * 1000.0).trunc() as i64
}
