#import "../lib.typ": infoblock

#pagebreak()

== Step 1/3: Generate an ELAN-file with linked media files

In step 1 we will locate all video clips (GoPro + insta360) that belong to a specific recording session. Video clips are then joined, and linked in the resulting ELAN-file. Note that video from insta360 X4 and later will result in two MP4-files, one for each lens/camera module.
// In step 1 we will locate all video clips (GoPro + VIRB) and FIT-files (VIRB) that belong to a specific recording session. Video clips are then joined, and linked in the resulting ELAN-file.

*Command:*
```sh
geoelan cam2eaf --source INDIR/VIRB_OR_GOPRO_CLIP.MP4 --indir INDIR/ --outdir OUTDIR/
```

*Output files GoPro (filename have been shortened):*
```sh
OUTDIR/GH010026/
├── GH010026.mp4             Joined video
├── GH010026.wav             Audio-file
├── GH010026.eaf             ELAN-file with pre-linked media files
├── GH010026.kml             KML-file
├── GH010026.geojson         GeoJSON-file
└── GH010026.txt             Paths to input clips used by FFmpeg
```

*Output files inssta360 (filename have been shortened):*
```sh
OUTDIR/GH010026/
├── VID_20181005_v0.mp4      Joined video, first lens
├── VID_20181005_v1.mp4      Joined video, second lens
├── VID_20181005_v0.wav      Audio-file
├── VID_20181005.eaf         ELAN-file with pre-linked media files
├── VID_20181005.kml         KML-file
├── VID_20181005.geojson     GeoJSON-file
└── VID_20181005.txt         Paths to input clips used by FFmpeg
```

// *Output files VIRB:*
// ```sh
// OUTDIR/VIRB0001-1/
// ├── 2017-05-29-13-05-42.fit  FIT-file with corresponding telemetry
// ├── VIRB0001-1.mp4           High-resolution video (concatenated)
// ├── VIRB0001-1_LO.mp4        Low-resolution video for ELAN (concatenated)
// ├── VIRB0001-1.wav           Extracted audio for ELAN (concatenated)
// ├── VIRB0001-1.eaf           ELAN-file with pre-linked media files
// ├── VIRB0001-1.kml           KML-file with all points logged for the session
// ├── VIRB0001-1.json          GeoJSON-file with all points logged for the session
// └── VIRB0001-1.txt           FFmpeg concatenation file, paths to input clips
// ```

=== Explanation of the command

The relevant sub-command is `cam2eaf`. Run `geoelan cam2eaf --help` for an overview.

By specifying any clip in the recording session  via `--source`, the remaining clips (GoPro + VIRB), including the corresponding FIT-file (VIRB), will be automatically located and joined, if they exist in the input directory `INDIR/`, including sub-directories. The result, including an ELAN-file with linked media files, will be saved to the output directory `OUTDIR/`.

If low-resolution clips (`.LRV`) are located, these will be linked in the ELAN-file. If not, the high-resolution video will be linked instead.
// If low-resolution clips (`.GLV`/`.LRV`) are located, these will be linked in the ELAN-file. If not, the high-resolution video will be linked instead.

#infoblock[
  *GPS in ELAN:* To insert geo-coordinates as a tier, use the `--geotier` flag (see _Geo-data in ELAN_). Downsampled by a factor of 10 by default.

  *IMU in ELAN:* To insert accelerometer and gyroscope data as a timeseries in ELAN use the `--imu` flag. Downsampled by a factor of 20 by default.
]

#infoblock[
  *TIP:* If your data is on a "spinning" hard drive, step 1 is usually much faster if `--indir` and `--outdir` is not on the same physical hard drive. Those with an #link("https://en.wikipedia.org/wiki/Solid-state_drive")[SSD] (standard on most modern laptops) should be fine running step 1. on a single drive however.
]
