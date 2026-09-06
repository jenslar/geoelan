#import "../lib.typ": infoblock

#pagebreak()

= Appendix

A few notes and help texts on ELAN, telemetry formats, video processing etc.

== GoPro and Garmin telemetry formats

Only GoPro Hero 5 Black and later use GoPro's GPMF format, earlier models are not supported. There are significant differences between Garmin's FIT-format and GoPro's GPMF-format. Here are a few:

#table(
  columns: 3,
  align: horizon,
  table.header(
    [], [*Garmin FIT*], [*GoPro GPMF*],
  ),
  [*Storage form*], [Separate file (binary)], [Embedded in MP4 (binary)],
  [*Time stamps*], [Explicit, absolute time stamps for each data point], [Absolute time stamps for GPS log, otherwise mostly derived from MP4 timing],
  [*GPS*], [Each point time stamped], [18Hz models: Logged once per 1-second cluster. 10Hz models: Timestamps for each point],
)

GoPro 10Hz GPS models are Hero 11 Black and later (Hero 12 Black has no onboard GPS, but Hero 13 Black does). VIRB Ultra 30 logs at 10Hz, but fitness watches usually log at 1Hz. GPS data differs between devices using Garmin's FIT format.

Both GoPro GPMF and Garmin FIT are binary formats, and thus can't be viewed in a text editor.

// === Documentation and development

// Support for GPMF (GoPro) and FIT (VIRB) formats were written from scratch for GeoELAN with the help of the official documentation for both formats.
// Support for GPMF (GoPro) and FIT (VIRB) formats were written from scratch for GeoELAN with the help of the official documentation for both formats.

// - Garmin FIT development kit and documentation: https://developer.garmin.com/fit/
// - GoPro GPMF documentation and example code: https://github.com/gopro/gpmf-parser

== GoPro

=== File structure

GoPro recording sessions are split over multiple clips depending on recording time, quality settings, and SD card size. GoPro provide an estimate here: https://community.gopro.com/s/article/GoPro-Camera-File-Chaptering-Information?language=en_US

=== SD Cards

GoPro cameras use microSD Cards. GoPro provide recommendations here: https://community.gopro.com/s/article/microSD-Card-Considerations?language=en_US.

=== Telemetry format

Starting with Hero 5 Black all GoPro cameras use a telemetry format called GPMF developed by GoPro. Currently, the best overview can be found in their Github repository: https://github.com/gopro/gpmf-parser.

== insta360

=== File structure

=== SD cards

=== Telemetry format


// == Garmin VIRB

// Note that the Garmin VIRB Ultra 30 is no longer available for purchase. Garmin currently has no replacement product.

// === File structure

// Ensure you preserve all files from a recording, including those in the `GMetrix` folder on the SD-card. It is almost impossible to determine which FIT-file goes with what clip just by looking at filenames.

// Example VIRB SDCard file structure:
// ```
// ├── DCIM
// │   └── 100_VIRB
// │       ├── VIRB0001-1.GLV           Recording session split up
// │       ├── VIRB0001-1.MP4           as 10 minutes clips. Low (GLV)
// │       ├── VIRB0001-2.GLV           and high (MP4) resolution clips.
// │       └── VIRB0001-2.MP4
// └── GMetrix
//     ├── 2017-01-01-12-00-00.fit      Telemetry files, a.k.a "FIT-files".
//     └── 2017-01-02-12-00-00.fit      May contain data, such as GPS-logs,
//                                      for multiple recording sessions.
// ```

// === The VIRB and the FIT-format

// To pair and match VIRB video clips belonging to the same recording sessions with a FIT-file unique identifiers (UUID) are embedded both within the original video clips and the FIT-files. Preserving these are key to synchronise and extract relevant GPS-data.

// When synchronising and locating data, GeoELAN will sometimes list all sessions present in the FIT-file. As a help, the number of video clips and the _UUID for the first clip_ in each session is listed.

// A single FIT-file may contain telemetry for multiple recording sessions. When the camera is turned on, it immediately starts logging data into a new FIT-file, regardless of a video being recorded or not. The camera will keep logging to this file until completely turned off. If turned on again, a new FIT-file will be created. All data points in a FIT-file are explicitly timestamped, which technically allows synchronisation against any data type in the file. Further, with the help of the built-in GPS, absolute timestamps can be derived for all data types. These can be used for documentation purposes or to synchronise against external data sources.

// For geo-referenced annotations, GeoELAN always embeds absolute timestamps in the resulting KML-file.

// The VIRB cameras split up recording sessions into video clips, each approximately 10 minutes in length, with no option to turn this off. To link VIRB video to its corresponding telemetry (e.g. coordinates logged by the GPS during the recording session), both the clips and the FIT-file contain UUIDs. When the user starts recording, a "video recording session start" message is logged to the current FIT-file together with the UUID embedded in the first clip, denoting the start of a recording session. Similarly, when recording ends, a "video recording session end" message is logged together with the UUID embedded in the last clip in the session. Since all logged FIT-data is timestamped, this creates a timeline for the session that can be related to any logged data in the FIT-file.

// *Matching MP4 and FIT-files via embedded UUIDs:*
// ```
//                                            ╭─────╮
//                     UUID                   │ MP4 │      VIRB001-1.MP4
//                    ╭───────────────────>   │     │
//                    │                       ╰─────╯
//                    │
//   "VIRBactioncameraULTRA30_Tall_2688_2016_29.9700       UUID (unique identifier)
//    _3937280306_32eed236_1_17_2017-01-28-05-16-40.fit"
//                    │
//                    │                       ╭─────╮
//                    ╰───────────────────>   │ FIT │      2019-01-03-14-23-54.fit
//                    Session start/end       │     │
//                    message containing UUID ╰─────╯
// ```


// *Logging telemetry and boundaries for a recording session in a FIT-file:*
// ```
//    VIRB turned on    Recording session                    VIRB turned off
//           │         ├─────────────────┤                          │
// Time    ──┼─────────┼─────────────────┼──────────────────────────┼────>
//           .         .                 .                          .
//           .         .                 .                          .
//           .         ╭─────┬─────┬─────╮                          .
//           .         │ MP4 │ MP4 │ MP4 │   Video clips            .
//           .         │     │     │     │   in recording session   .
//           .         ╰─────┴─────┴─────╯                          .
//           .         .  │     │     │  .                          .
//           .   VIRB001-1.MP4  │     │  .                          .
//           .         VIRB001-2.MP4  │  .                          .
//           .         .     VIRB001-3.MP4                          .
//           .         .                 .                          .
// FIT-file  .         .                 .                          .
// time span ├─────────┼─────────────────┼─────────────────────────>│
//           │         │                 │                          │
//        Logging   Session           Session                    Logging
//        starts     start              end                       stops
//           .      message           message                       .
//           .                                                      .
//           └──────────────────────────┬───────────────────────────┘
//                                   ╭─────╮
//                                   │ FIT │
//                                   │     │
//                                   ╰─────╯
//                           2019-01-03-14-23-54.fit
// ```

// The VIRB logs location, barometric pressure, and rotation among many other data types. Since the FIT-format is not a text based data format, and thus cannot be inspected using a text editor, the `inspect` command allows for some exploration of a FIT-file (see command _inspect_). GeoELAN will also help out with matching recording sessions to the corresponding FIT-files (see commands _virb2eaf_, and _locate_).

// === Preserving UUIDs

// Concatenating or converting the video clips will usually discard the UUIDs, so the user is advised to save the original video clips. The `inspect` command can be used to display the UUID for a specific VIRB MP4-file, just run `geoelan inspect --video VIRBVIDEO.MP4` with no other options.

// Most of the commands allow for selecting UUID from those present in the relevant FIT-file when matching files or geo-referencing annotations. The `locate` command can also be used to locate all files for a specific session.

// === Video file management and options

// On the VIRB MicroSD card, the low-resolution clips have a `.GLV` extension. These are generated by the VIRB for quick viewing on the internal camera display. If available, GeoELAN will prefer to link these in the ELAN-file over the high-resolution video due to their smaller size (both resolutions will still be concatenated by default). GeoELAN will not be able to identify the low-resolution `.GLV` as such if renamed to `.MP4` and they may even be mistaken for the high-resolution versions. If you only require the low-resolution videos to be concatenated, use the `--low-res-only` flag when running `virb2eaf`. This will ignore the high-resolution `.MP4`-files as a concatenation target, with an option to copy these as-is (`--copy`) to the output directory (see the _virb2eaf_ section for further information).

== FFmpeg

The `cam2eaf` command requires #link("https://www.ffmpeg.org")[FFmpeg] for joining MP4-clips and to extract the audio track as a WAV-file (required to display a wave form in ELAN while annotating).

The video and audio streams are by default only concatenated, not converted, to avoid data loss and to save time, but note that *VIRB UUID and GoPro telemetry will still be discarded - save the original files*.

There are two main options for installing FFmpeg:
1. Download the _static build_ of FFmpeg, and specify its path using the `--ffmpeg` option
2. Install via a _package manager_. FFmpeg will be automatically available to `cam2eaf` in this case.

#infoblock()[
  *Static build:*

  The _static build_ option means that the relevant media codecs are included in a single, executable file that can be used as is. The [FFmpeg download page](https://ffmpeg.org/download.html) provides links to static builds for macOS, Windows and Linux. Put the downloaded `ffmpeg`-file in a convenient location and use the `--ffmpeg` option when running `cam2eaf`. Optionally moving or [symlinking](https://en.wikipedia.org/wiki/Symbolic_link) this file to a directory in #link("https://en.wikipedia.org/wiki/PATH_(variable)")[PATH] will yield the same result as using a package manager below.

  *Package manager:*

  Installing via a _package manager_ means the `ffmpeg` command can be executed from anywhere in a terminal. Linux distributions usually come with one pre-installed. For macOS #link("https://brew.sh")[Homebrew] is a popular choice, whereas Windows has #link("https://chocolatey.org")[Chocolatey] (or #link("https://docs.microsoft.com/en-us/windows/wsl/")[WSL]). This option means you do not have to specify the location of `ffmpeg` each time `cam2eaf` is run. If a package manager is not for you, go with the _static build_ for your platform.
]

== ELAN

#link("https://archive.mpi.nl/tla/elan")[ELAN] is a completely free, advanced tool for time-aligned annotations of audiovisual media developed by the #link("https://archive.mpi.nl/tla/")[The Language Archive], Max Planck Institute for Psycholinguistics in Nijmegen.

While it is well-known in academia, and particularly in the humanities for transcribing recordings, its use goes well beyond this, since anything observed can be annotated, and thus time-aligned. Annotations are multi-layered, and kept aligned in parallel on separate tiers, similar to multi-track audio editors.

The #link("https://www.mpi.nl/tools/elan/EAF_Annotation_Format_3.0_and_ELAN.pdf")[ELAN Annotation Format] is XML-based which makes it both human-readable and fairly straightforward to parse.

- Download (Windows, macOS, Linux): https://archive.mpi.nl/tla/elan/download
- Documentation: https://archive.mpi.nl/tla/elan/documentation

== GeoELAN Rust crates

GeoELAN is written in #link("https://www.rust-lang.org")[Rust]. Four libraries (aka crates) were developed in parallel with the tool itself.

These Rust crates are not yet available on #link("https://crates.io")[crates.io], but can be specified as a git resource in `Cargo.toml` (see the respective repository URLs).

Crates were developed for GeoELAN:
- `eaf-rs`
    - Read, write, and process EAF-files.
    - Repository: https://github.com/jenslar/eaf-rs
- `gpmf-rs`:
    - Read GoPro telemetry.
    - Repository: https://github.com/jenslar/gpmf-rs
- `insta-rs`:
    - Read insta360 telemetry.
    - Repository: https://github.com/jenslar/insta-rs
// - `fit-rs`:
//     - Read Garmin FIT-files. Supports custom developer messages.
//     - Repository: https://github.com/jenslar/fit-rs
- `mp4iter`:
    - Extract track information, samples, and various kinds of data in an MP4 file.
    - Repository: https://github.com/jenslar/mp4iter

Data extracted with both `gpmf-rs` and `fit-rs` will mostly require further processing. Support for this is built-in for some data types (e.g. GPS data, since this is fundamental for GeoELAN, some processing of sensor data as well), but for others you will have to develop and expand on this yourself. A first pass, extracting and parsing data, should always work for both crates. GeoELAN's `inspect` command with the `--verbose` flag or `--type` option prints data in this "raw" form.
