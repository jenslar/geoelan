use std::path::PathBuf;

use clap::{Args, crate_version};
use geoelan_lib::{GeoElanError, init_logging_info_clean, writefile};
use log::info;
use time::OffsetDateTime;

const ABOUT: &'static str = "Show the manual or save to disk as PDF.";

#[derive(Args, Debug, Clone)]
#[command(
    name = "manual",
    about = ABOUT,
    term_width = 80,
    // visible_alias = "m",
)]
pub struct Manual {
    #[arg(
        help = "Export manual as PDF.",
        long = "pdf",
    )]
    pdf: bool,

    #[arg(
        help = "Where to save PDF.",
        long = "pdf-dir",
    )]
    outdir: Option<PathBuf>
}

impl Manual {
    pub fn run(&self) -> Result<(), GeoElanError>{
        init_logging_info_clean();

        if self.pdf {
            return self.pdf_write()
        }

        info!("Nothing to do");
        // TODO plain text option if no args after typst release HTML/TXT output
        Ok(())
    }

    fn pdf_path(&self) -> PathBuf {
        let name = format!("GeoELAN-{}-{}",
            crate_version!(),
            OffsetDateTime::now_utc().date(),
        );
        if let Some(dir) = self.outdir.as_deref() {
            dir.join(name).with_extension("pdf")
        } else {
            // crate version contains dots (e.g 3.0.0) so added_extension()
            // required or the part before the last dot will be replaced...
            PathBuf::from(name).with_added_extension("pdf")
        }
    }

    fn pdf_write(&self) -> Result<(), GeoElanError> {
        let content = include_bytes!("../../../doc/cli/geoelan.pdf");
        let path = self.pdf_path();
        match writefile(content, &path, false)? {
            true => info!("Wrote PDF manual to {}", path.display()),
            false => info!("Aborted writing PDF manual"),
        }
        Ok(())
    }
}
