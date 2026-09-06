use std::{collections::HashSet, path::{Path, PathBuf}, process::Command};
use gpmf_rs::DeviceName;
use log::{self, debug, error, info};
use mp4iter::Mp4;

use crate::{GeoElanError, Source, SourceDevice, support::{affix_file_name, writefile}};

pub struct Media<'a> {
    ffmpeg: PathBuf,
    source: &'a Source,
}

impl <'a> Media<'a> {
    pub fn ffmpeg_cmd_default() -> PathBuf {
        if cfg!(windows) {
            PathBuf::from("ffmpeg.exe")
        } else {
            PathBuf::from("ffmpeg")
        }
    }

    // pub fn ffmpeg_cmd() -> Option<PathBuf> {
    pub fn ffmpeg_cmd() -> Result<PathBuf, GeoElanError> {
        // let shell = if cfg!(target_os = "windows") {
        //     std::env::var("COMSPEC")
        //         .unwrap_or_else(|_| "cmd.exe".to_string())
        // } else if cfg!(target_os = "macos") {
        //     std::env::var("SHELL")
        //         .unwrap_or_else(|_| "/bin/zsh".to_string())
        // } else {
        //     // linux, non-macos unix?
        //     std::env::var("SHELL")
        //         .unwrap_or_else(|_| "/bin/sh".to_string())
        // };
        // Command::new(shell)
        //     .arg()
        let ffmpeg = Self::ffmpeg_cmd_default();
        // let path = std::env::var_os("PATH")?; // windows ok?
        let path = std::env::var("PATH")
            .map_err(|err| GeoElanError::map_context(err, "PATH variable not found"))?; // windows ok?
        std::env::split_paths(&path)
            .map(|dir| dir.join(&ffmpeg))
            .find(|candidate| candidate.is_file())
            .ok_or(GeoElanError::DerivePathError.context(&format!("Could not locate FFmpeg, PATH: {path}")))
    }

    // pub fn ffmpeg() {
    //     if cfg!(feature = "bundle_ffmpeg") {
    //         #[cfg(all(target_os = "windows", target_arch = "x86_64"))]
    //             const FFMPEG_BYTES: &[u8] =
    //                 include_bytes!("../bin/x86_64-pc-windows-gnu/ffmpeg.exe");
    //     }
    // }

    pub fn new(source: &'a Source, ffmpeg: Option<&Path>) -> Result<Self, GeoElanError> {
        let ffmpeg_cmd = match ffmpeg {
            Some(path) => path.canonicalize()?,
            None => Self::ffmpeg_cmd()?,
                // .map_err(|err| err.context("Could not locate FFmpeg"))?,
                // .ok_or(GeoElanError::DerivePathError.context("Could not locate FFmpeg"))?,
        };
        Ok(Self {
            ffmpeg: ffmpeg_cmd,
            source,
        })
    }

    pub fn new_old(source: &'a Source, ffmpeg: Option<&Path>) -> Self {
        Self {
            ffmpeg: ffmpeg.map(PathBuf::from).unwrap_or(Self::ffmpeg_cmd_default()),
            // ffmpeg: ffmpeg.map(|p| p.canonicalize()).unwrap_or(Self::ffmpeg_default()),
            source,
        }
    }

    /// Returns `true` if there are multiple video
    /// streams/tracks in the source (360 cameras).
    pub fn is_multi_stream(&self) -> bool {
        match self.source.device() {
            SourceDevice::GoPro(device_name) => match device_name {
                DeviceName::Max
                | DeviceName::Max2 => true,
                _ => false,
            },
            SourceDevice::Insta360(_device) => true, // only for X3 and later, two files before that
            SourceDevice::Unknown
            | SourceDevice::GoProGeneric
            | SourceDevice::Insta360Generic => false,
        }
    }

    /// Returns internal identifiers for all video tracks in input clips.
    /// The returned IDs corresponds to the video tracks in a single clip
    /// and have been verified to match those in every clip in the session.
    ///
    /// Will raise an error if number of video tracks differ,
    /// or if internal video track IDs do not match between the clips.
    pub fn video_track_id(&self) -> Result<Vec<u32>, GeoElanError> {
        // indeces hashset must contain a single item to ensure
        // all clips have the same number of video tracks and
        // the same video track IDs
        let indeces = self.source
            .paths()
            .iter()
            .map(|path| Ok(Mp4::new(path)?.video_track_id(false)?))
            .collect::<Result<HashSet<Vec<u32>>, GeoElanError>>()?;
        // If all files have the same video track ID
        // the HashSet should only contain a single value.
        if indeces.len() > 1 {
            return Err(GeoElanError::VideoTrackNumberMismatch)
        };

        let mut indeces_vec = indeces.into_iter().flatten().collect::<Vec<u32>>();
        indeces_vec.sort(); // just in case someone expects the result to be sorted...

        Ok(indeces_vec)
    }

    /// Joins media clips and extracts WAV file.
    /// Resulting files will be named and saved to a sub-dir
    /// to `outdir` named after first and last clip
    /// in session `outdir/FIRST-LAST/`.
    ///
    /// `video_track_index` corresponds to track index
    /// for 360 files with multi-track video streams
    /// (e.g. insta360 X series) as read by ffmpeg.
    fn join_single_track(
        &self,
        outdir: &Path,
        extract_wav: bool,
        video_track_index: Option<usize>,
    ) -> Result<(PathBuf, Option<PathBuf>), GeoElanError> {
        let mut video = self.source.export_file_path(&outdir, "mp4", true)?;
        // For e.g. insta360 360-video with multiple tracks
        if let Some(index) = &video_track_index {
            video = affix_file_name(&video, None, Some(&format!("_v{index}")), None, None);
        }
        debug!("Video out path set to {}", video.display());

        // ffmpeg concatenation list (dirs should already exist now)
        let concat = self.source.export_file_path(&outdir, "txt", true)?;
        debug!("FFmpeg concat file path set to {}", concat.display());

        let concat_content: String = self.source
            .paths()
            .iter()
            .map(|path| format!("file \'{}\'\n", path.display()))
            .collect();

        // write concatenation list, ok to overwrite
        if writefile(concat_content.as_bytes(), &concat, true)? {
            info!("  Wrote FFmpeg file list to {}", concat.display());
        }

        if video.exists() {
            info!("  Video target already exists. Skipping.");
        } else {
            info!("  Joining clips to {}...", video.display());

            let concat_str = concat.display().to_string();
            let video_str = video.display().to_string();
            let video_track_index_str = video_track_index.map(|index| format!("0:v:{index}"));

            let ffmpeg_args = if let Some(track_index) = &video_track_index_str {
                vec![
                    "-f", "concat", // concatenate
                    "-safe", "0", // ignore safety warning leading to exit
                    "-i", &concat_str, // concatenation file list as input
                    "-f", "mp4", // force mp4 container
                    "-map", track_index, // video track mapping
                    "-map", "0:a:0", // is this necessary? just copy stream as per usual? or the below -c copy is enough?
                    "-c", "copy", // copy audio+video data as is, no re-encoding
                    &video_str,
                ]
            } else {
                vec![
                    "-f", "concat", // concatenate input clips
                    "-safe", "0", // ignore safety warning leading to exit
                    "-i", &concat_str, // use file list as input
                    "-c", "copy", // copy audio+video data as is, no re-encoding
                    &video_str,
                ]
            };

            // Fails for .app bundle but not "naked" binary: "not found", presumably ffmpeg binary?
            Command::new(&self.ffmpeg)
                .args(&ffmpeg_args)
                .output()
                .map_err(|e| GeoElanError::map_context(e, "Failed to join clips"))?;

            info!("  Wrote {}{}",
                video.display(),
                if let Some(index) = &video_track_index {format!(" (video track index: {index})")} else {String::new()}
            );
        }

        let audio = match extract_wav {
            true => Some(Self::wav(&self, &video)?),
            false => None
        };

        Ok((video, audio))
    }

    /// Extracts audio file to the same dir as input video,
    /// and sets the filename to that of the video with "wav"
    /// extension.
    pub fn wav(&self, video: &Path) -> Result<PathBuf, GeoElanError> {
        let audio = video.with_extension("wav");
        debug!("Audio out path set to {}", video.display());
        if audio.exists() {
            info!("  Audio target already exists. Skipping.");
        } else {
            info!("  Extracting audio to {}", audio.display());

            let video_str = video.display().to_string();
            let audio_str = audio.display().to_string();

            Command::new(&self.ffmpeg)
                .args(&[
                    "-i",
                    &video_str, // use video concat output as input
                    "-vn",            // ensure no video (unecessary)
                    &audio_str,
                ])
                .output()?;

            info!("  Wrote {}", audio.display());
        }
        Ok(audio)
    }

    /// Join clips that contain a single or multiple video streams.
    ///
    /// 360 videos from newer insta360 cameras contain two video tracks,
    /// one for each camera module
    /// (X3 and later, X2 and earlier generated one file
    /// for each camera module).
    ///
    /// GoPro Max series seem to generate a single video
    /// stream for all videos with image streams stiched
    /// (unknown projection).
    ///
    /// This will result in as many videos as there are
    /// video tracks in the input clips. Number of video tracks
    /// and track IDs are verified to match in number and value,
    /// before attempting to join.
    ///
    /// Conventional cameras, such as the GoPro Hero series, will
    /// result in a single, joined video file.
    pub fn join(
        &self,
        outdir: &Path,
        extract_wav: bool,
    ) -> Result<(Vec<PathBuf>, Option<PathBuf>), GeoElanError> {
        let mut video_out: Vec<PathBuf> = Vec::new();
        let mut audio_out: Option<PathBuf> = None;

        let video_track_indeces = self.video_track_id()?;
        let len = video_track_indeces.len();
        if video_track_indeces.len() > 1 {
            for (index, _trackid) in video_track_indeces.into_iter().enumerate() {
                // do not use actual MP4 track ID, ffmpeg uses the track index (0-based) so .enumerate() instead
                info!("  Processing video track {}/{len}...", index + 1);

                // only one audio track needed
                let exwav = extract_wav && audio_out.is_none();
                match self.join_single_track(outdir, exwav, Some(index)) {
                    Ok((video, audio)) => {
                        video_out.push(video);
                        if audio.is_some() && audio_out.is_none() {
                            audio_out = audio;
                        }
                    },
                    Err(err) => {
                        error!("Failed to join multi-track video at clip {}/{len}: {err}", index + 1);
                        return Err(err)
                    },
                }

            };
        } else {
            let (video, audio) = self.join_single_track(outdir, extract_wav, None)?;
            video_out.push(video);
            audio_out = audio;
        }

        Ok((video_out, audio_out))
    }
}
