//! Tasks/pipelines share between GUI/CLI versions.

pub mod cam2eaf;
pub mod eaf2geo;
pub mod inspect;
pub mod locate;
pub mod plot;

pub use cam2eaf::{cam2eaf_single, cam2eaf_batch};
pub use eaf2geo::{eaf2geo_from_eaf, eaf2geo_from_source};
