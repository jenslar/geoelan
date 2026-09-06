use std::path::Path;

use crate::{SourceDevice, Scope, Source};

pub fn locate_single(
    device: Option<&SourceDevice>,
    video: Option<&Path>,
    dir: Option<&Path>
) {
    match (device, video, dir) {
        // device and dir
        (Some(dev), None, Some(d)) => {

        },
        // use video parent dir
        (None, Some(vid), None) => todo!(),
        // use specified dir
        (None, Some(vid), Some(d)) => todo!(),
        _ => ()
        // (Some(_), None, None) => todo!(),
        // (Some(_), Some(_), None) => todo!(),
        // (None, None, None) => todo!(),
        // (None, None, Some(_)) => todo!(),
        // (Some(_), Some(_), Some(_)) => todo!(),
    }
    // let source = Source::new(video, dir, &Scope::Session)
}
