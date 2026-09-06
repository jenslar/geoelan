use std::{fs::File, io::{BufWriter, Write}, path::{Path, PathBuf}};

use clap::Args;
use log::{error, info};
// use geoelan_lib::mp4iter::{Mp4, Track, TrackIdentifier};

use geoelan_lib::{
    GeoElanError, GoProFile, InstaFile, Mp4, Scope, Source, SourceDevice, Track, TrackIdentifier, Units, affix_file_name, confirm, init_logging_info_clean,
};

const ABOUT: &'static str = "Inspect video, GoPro GPMF data, and insta360 X4, X5 data. Mostly a technical aid for displaying information on MP4 structure, tracks, and telemetry in raw form etc.";

#[derive(Args, Debug, Clone)]
#[command(
    name = "inspect",
    about = ABOUT,
    term_width = 80,
    // visible_alias = "i",
)]
pub struct Inspect {
    // General

    #[arg(
        help = "Source MP4 file to inspect.",
        short = 's', long = "source",
        value_name = "MP4-FILE",
    )]
    source_path: PathBuf,

    #[arg(
        help = "Input directory for locating files.",
        short, long,
        value_name = "DIR",
    )]
    indir: Option<PathBuf>,

    #[arg(
        help = "Output directory for data exports. Defaults to input video directory.",
        short, long,
        value_name = "DIR",
    )]
    outdir: Option<PathBuf>,

    #[arg(
        help = "Locate and compile data for remaining clips in recording session.",
        short, long = "session",
        conflicts_with_all = ["tree", "offsets", "samples"], // can not conflict with fit (VIRB)
    )]
    derive_session: bool,

    #[arg(
        help = "Print MP4 internal atom/box structure as a tree.",
        long = "tree",
        conflicts_with_all = ["metadata", "offsets", "samples"],
    )]
    print_mp4_tree: bool,

    #[arg(
        help = "Print MP4 internal metadata ('udta' atom).",
        short = 'm', long = "metadata",
        conflicts_with_all = ["tree", "offsets", "samples", "tree"],
    )]
    print_mp4_metadata: bool,

    #[arg(
        help = "Print MP4 sample byte offsets for specified track.",
        long = "offsets",
        value_name = "MP4-TRACK-ID",
        conflicts_with_all = ["tree", "metadata", "samples"],
    )]
    print_mp4_offsets: Option<String>,

    #[arg(
        help = "Print MP4 raw sample data for specified track.",
        long = "samples",
        value_name = "MP4-TRACK-ID",
        conflicts_with_all = ["tree", "metadata", "offsets"],
    )]
    print_mp4_samples: Option<String>,

    #[arg(
        help = "Dump MP4 raw sample data to disk for specified track.",
        long = "dump",
        value_name = "MP4-TRACK-ID",
        conflicts_with_all = ["tree", "meta", "offsets"],
    )]
    dump_mp4_samples: Option<String>,

    #[arg(
        help = "Print telemetry in its raw form.",
        short = 't', long = "telemetry",
    )]
    print_telemetry: bool,

    #[arg(
        help = "Filter and print specified telemetry in its raw form.",
        short = 'f', long = "filter", // was 'type'
        value_name = "DATA-TYPE",
        conflicts_with = "verbose",
    )]
    print_filter_telemetry: Option<String>,

    #[arg(
        help = "Print byte offsets in MP4 for insta360 telemetry.",
        long = "insta-offsets",
        visible_alias = "io"
    )]
    print_insta_offsets: bool,
}

impl Inspect {
    pub fn run(&self) -> Result<(), GeoElanError> {
        // TODO
        // - print raw insta360 telemetry

        init_logging_info_clean();

        if self.print_mp4_tree {
            return self.print_mp4_tree()
        }
        if self.print_mp4_offsets.is_some() {
            return self.print_mp4_offsets()
        }

        if self.print_mp4_metadata {
            return self.print_mp4_meta()
        }

        if self.print_telemetry || self.print_filter_telemetry.is_some() {
            let result = match self.device().generic() {
                SourceDevice::GoProGeneric => self.inspect_gopro_telemetry(),
                SourceDevice::Insta360Generic => self.inspect_insta_telemetry(),
                _ => Err(GeoElanError::UnknownDevice),
            };
            return result
        }

        if self.print_insta_offsets {
            let result = match self.device().generic() {
                SourceDevice::GoProGeneric => Err(GeoElanError::NotInsta),
                SourceDevice::Insta360Generic => self.print_insta_offsets(),
                _ => Err(GeoElanError::UnknownDevice),
            };
            return result
        }

        if self.dump_mp4_samples.is_some() {
            return self.dump_mp4_samples()
        }

        // if self.export_gps {
        //     return self.export_gps()
        // }

        // if self.export_csv.is_some() {
        //     return self.export_csv()
        // }

        // if self.print_gps {
        //     return self.print_gps()
        // }

        // if self.print_imu.is_some() {
        //     return self.print_imu()
        // }

        // Else display general MP4 info
        self.print_mp4_info()
    }

    fn source(&self) -> Result<Source, GeoElanError> {
        match SourceDevice::from_path(&self.source_path) {
            SourceDevice::Unknown => Source::generic(&self.source_path),
            _ => Source::new(&self.source_path, self.indir.as_deref(), &self.scope())
        }
    }

    fn scope(&self) -> Scope {
        match self.derive_session {
            true => Scope::Session,
            false => Scope::File,
        }
    }

    fn device(&self) -> SourceDevice {
        SourceDevice::from_path(&self.source_path)
    }

    fn print_mp4_tree(&self) -> Result<(), GeoElanError> {
        let mp4 = Mp4::new(&self.source_path)?;

        // Print atom fourcc, size, offsets
        // 'sizes' contains 'atom size - 8' since 8 byte header is already read.
        // Each value will decrease until it's 0 which flags that it shold be removed.
        // Last value is added last and will be removed first as it indicates
        // the container atom is child to another container atom.
        let mut sizes: Vec<u64> = Vec::new();
        for header in mp4.into_iter() {
            let mut pop = false;
            let indent = sizes.len();

            let is_container = header.is_container();
            for size in sizes.iter_mut() {
                if is_container {
                    *size -= 8;
                } else {
                    *size -= header.atom_size();
                }
                if size == &mut 0 {
                    pop = true;
                }
            }

            info!(
                "{}{} @{} size: {}",
                "    ".repeat(indent as usize),
                header.name().to_str(),
                header.offset(),
                header.atom_size(),
            );

            if is_container {
                sizes.push(header.atom_size() - 8);
            }

            if pop {
                loop {
                    match sizes.last() {
                        Some(&0) => {let _popped = sizes.pop();},
                        _ => break,
                    }
                }
            }
        }

        Ok(())
    }

    fn print_mp4_offsets(&self) -> Result<(), GeoElanError> {
        // if let (Some(video), Some(track_id)) = (self.video.as_deref(), self.print_mp4_offsets.as_deref()) {
        //     let mut mp4 = mp4iter::Mp4::new(video)?;
        if let Some(track_id) = self.print_mp4_offsets.as_deref() {
            let mut mp4 = Mp4::new(&self.source_path)?;
            let track_identifier = TrackIdentifier::from(track_id);
            let track = Track::new(&mut mp4, track_identifier, false)?;

            for (i, offset) in track.offsets().enumerate() {
                info!(
                    "[{:4} {}/{}] @{:<10} size: {:<6} duration: {}",
                    i + 1,
                    track.name(),
                    track.id(),
                    offset.position,
                    offset.size,
                    offset.duration
                )
            }
        }

        Ok(())
    }

    fn print_mp4_info(&self) -> Result<(), GeoElanError> {
        let mut mp4 = Mp4::new(&self.source_path)?;
        let tracks = mp4.track_list(false)?;

        info!("┌─ Video summary ─");
        info!("│");
        info!("│ Track ID │ Track name       │ Duration    │ Samples │ Type │ Media info");
        info!("├──────────┼──────────────────┼─────────────┼─────────┼──────┼──────────────");
        for track in tracks.iter() {
            let track_type = track.sub_type();
            let media_info = match track.sub_type() {
                "vide" => {
                    format!(
                        "Video ({}x{} @ {:.2} fps)",
                        track.width(),
                        track.height(),
                        track.frame_rate(),
                    )
                }
                "soun" => format!(
                    "Audio ({} Hz)",
                    track
                        .sample_rate()
                        .map(|s| s.to_string())
                        .unwrap_or("Unknown".to_owned())
                ),
                "tmcd" => "Timecode".to_string(),
                _ => "Unknown".to_string(),
            };
            info!(
                "│       {:2} │ {:16} │ {:10.3}s │ {:7} │ {track_type} │ {media_info}",
                track.id(),
                track.name(),
                track.duration().as_seconds_f64(),
                track.offsets().len(),
            );
        }

        info!("├──────────┴──────────────────┴─────────────┴─────────┴──────┴──────────────");

        // let source =  Source::new(video, None, &Scope::Single)?;
        let source =  self.source()?;
        let has_gps = source.has_geo()?;
        info!("│ Device:        {}", source.device().to_string());
        info!("│ Resolution:    {}x{}{}",
            source.width(),
            source.height(),
            if source.device().is_insta() && source.session().is_high_res() {" (for each camera module)"} else {""}
        );
        info!("│ Creation time: {}", source.creation_time.to_string());
        info!("│ Duration:      {}min {}s", source.duration.whole_minutes().to_string(), source.duration.subsec_milliseconds() as f64 / 1000.);
        info!("│ GPS:           {}", has_gps);
        info!("└───────");
        // info!("Resolution:    {}x{}", source.session().width().unwrap_or_default(), source.session().height().unwrap_or_default());
        // info!("Creation time: {}", source.session().creation_time().map(|dt| dt.to_string()).unwrap_or("Unknown".to_string()));
        // info!("Duration:      {}min {}s", source.duration().whole_minutes().to_string(), source.duration().subsec_milliseconds() as f64 / 1000.);

        info!("┌─ Telemetry ─");
        info!("│");
         match self.device().generic() {
            SourceDevice::GoProGeneric => self.inspect_gopro_telemetry(),
            SourceDevice::Insta360Generic => self.inspect_insta_telemetry(),
            _ => Err(GeoElanError::UnknownDevice),
        }?;
        info!("└───────");
        Ok(())
    }

    fn print_mp4_meta(&self) -> Result<(), GeoElanError> {
        let device = self.device();
        if device.is_gopro() {
            let gpfile = GoProFile::new(&self.source_path)?;

            // Raw bytes in udta section
            info!("────────────────────────────────");
            info!(" Custom user data ('udta' atom)");
            info!("────────────────────────────────");
            for (fourcc, bytes) in gpfile.meta().iter_raw() {
                let len = bytes.len();
                if len > 2_000 {
                    info!("[{fourcc} | {len:4}] [ <SIZE EXCEEDS PRINT MAX> ]");
                } else {
                    let hex = bytes
                        .iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ");
                    info!("[{fourcc} | {len:4} bytes] [{hex}]");
                }
            }

            // GPMF formatted data in udta section
            info!("──────────────────────────────");
            info!("  GPMF metadata ('udta' atom)");
            info!("──────────────────────────────");
            gpfile.meta().gpmf().print();

            return Ok(())
        }

        if device.is_insta() {
            let mut mp4 = Mp4::new(&self.source_path)?;

            // Raw bytes in udta section
            info!("────────────────────────────");
            info!(" Metadata (MP4 'udta' atom)");
            info!("────────────────────────────");
            for (fourcc, bytes) in mp4.user_data_cursors()?.into_iter() {
                let vec = bytes.into_inner();
                let len = vec.len();
                if len > 2_000 {
                    info!("[{fourcc} | {len:4}] [ <SIZE EXCEEDS PRINT MAX> ]");
                } else {
                    let hex = vec
                        .iter().map(|b| format!("{b:02X}")).collect::<Vec<_>>().join(" ");
                    info!("[{fourcc} | {len:4} bytes] [{hex}]")
                }
            }

            // isnta360 extra metadata. Not part of MP4 structure.
            info!("────────────────────────────");
            info!("  insta360 extra telemetry");
            info!("────────────────────────────");
            let ifile = InstaFile::new(&self.source_path)?;
            ifile.print_metadata();
        }

        Ok(())
    }

    fn dump_mp4_samples(&self) -> Result<(), GeoElanError> {
        if let Some(track_id) = self.dump_mp4_samples.as_deref() {
            let mut mp4 = Mp4::new(&self.source_path)?;
            let track_identifier = TrackIdentifier::from(track_id);
            let mut track = Track::new(&mut mp4, track_identifier, false)?;

            let name = track.name().to_string();
            let id = track.id();

            info!(
                "Track {name}/{id} selected. Total sample size: {} bytes.",
                track.size()
            );
            let msg = format!(
                "This will write {} of data to disk. Continue?",
                Units::from(track.size())
            );
            if !confirm(&msg)? {
                info!("Aborting.");
                return Ok(());
            }

            // Raw data file
            let outfile_data_path = self.outfile(None, None, Some(&format!("_TRACK_{name}_{id}")), "bin")
                .ok_or(GeoElanError::DeriveOutputPathError)?;
            let mut outfile_data = File::create_new(&outfile_data_path)?;
            let mut writer_data = BufWriter::new(&mut outfile_data);

            // CSV file with sample size and relative start timestamp for each
            let outfile_meta_path = outfile_data_path.with_extension("csv");
            let mut outfile_meta = File::create_new(&outfile_meta_path)?;
            let mut writer_meta = BufWriter::new(&mut outfile_meta);
            // Write CSV headers
            writer_meta.write(b"SAMPLE_SIZE,SAMPLE_TIMESTAMP_MS,SAMPLE_DURATION_MS\n")?;

            let mut bytes_written_data = 0;
            let mut bytes_written_meta = 0;
            for result in track.samples() {
                let sample = result?;
                // Write sample data
                bytes_written_data += writer_data.write(sample.raw())?;
                // Write size and timestamp
                let (timestamp, duration) = sample.time();
                bytes_written_meta += writer_meta.write(
                    format!("{},{},{}\n",
                        sample.len(),
                        timestamp.whole_milliseconds(),
                        duration.whole_milliseconds()
                    )
                    .as_bytes())?;
            }
            info!("[RAW] Wrote {bytes_written_data} bytes to {}", outfile_data_path.display());
            info!("[RAW] Wrote {bytes_written_meta} bytes to {}", outfile_meta_path.display());
        }

        Ok(())
    }

    fn inspect_gopro_telemetry(&self) -> Result<(), GeoElanError> {
        let source = Source::new(&self.source_path, self.indir.as_deref(), &self.scope())?;
        if !source.device().is_gopro() {
            error!("Not a GoPro device or unsupported model.")
        }
        let gpmf = source.gpmf()?;
        if self.print_telemetry {
            gpmf.print();
        } else if let Some(datatype) = self.print_filter_telemetry.as_deref() {
            for (i, stream) in gpmf.filter_iter(datatype).enumerate() {
                stream.print(Some(i+1), Some(stream.len()));
            }
        } else {
            info!("│ Total: {} data streams (~1 second of logged data/stream)\n│ ", gpmf.len());
            info!("│ Data types:");
            for datatype in gpmf.types().iter() {
                info!("│    {datatype}");
            }
        }
        if source.len() > 1 {
            info!("GoPro telemetry was compiled from the following clips:");
            for (i, path) in source.paths().iter().enumerate() {
                info!("  {:2}. {}", i+1, path.display());
            }
        }

        Ok(())
    }

    fn inspect_insta_telemetry(&self) -> Result<(), GeoElanError> {
        let source = Source::new(&self.source_path, self.indir.as_deref(), &self.scope())?;
        if !source.device().is_insta() {
            error!("Not a GoPro device or unsupported model.")
        }
        if self.print_telemetry {
            info!("(!) Printing raw insta360 telemetry is not yet implemented");
        } else {
            for datatype in source.data_types()? {
                info!("│    {datatype}");
            }
        }

        Ok(())
    }

    fn print_insta_offsets(&self) -> Result<(), GeoElanError> {
        let ifile = InstaFile::new(&self.source_path)?;
        let mp4_len = ifile.file_size;
        let tlm_len = ifile.telemetry.len();
        info!("│  Type      │ Format   │ Size      │ Offset, telemetry │ Offset, MP4");
        info!("├────────────┼──────────┼───────────┼───────────────────┼─────────────");
        for offset in ifile.offsets().iter() {
            let format = match offset.format() {
                0 => "Binary",
                1 => "Protobuf",
                _ => "Unknown"
            };
            info!("│ {0:<10} │ {1:<8} │ {2:9} │ {3:17} │ {4}",
                offset.record_type().to_string(),
                format,
                offset.record_size(),
                offset.offset(),
                offset.pos_mp4(mp4_len, tlm_len as u32) // incorrect...
            )
        }
        info!("File size:        {mp4_len}");
        info!("Telemetry offset: {}", mp4_len - tlm_len as u64);
        info!("Telemetry size:   {tlm_len}");

        Ok(())
    }

    fn outfile(
        &self,
        file_name: Option<&Path>,
        prefix: Option<&str>,
        suffix: Option<&str>,
        extension: &str
    ) -> Option<PathBuf> {
        match self.outdir.as_deref() {
            Some(dir) => {
                let path = dir.join(file_name.unwrap_or(Path::new(self.source_path.file_name()?)));
                Some(affix_file_name(&path, prefix, suffix, Some(extension), Some("_")))
            },
            None => Some(affix_file_name(&self.source_path, prefix, suffix, Some(extension), Some("_"))),
        }
    }
}
