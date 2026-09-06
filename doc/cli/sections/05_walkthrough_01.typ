#import "../lib.typ": infoblock

#pagebreak()

= Example walkthrough

// This section describes how GeoELAN can be used to geo-reference ELAN-annotations. Please refer to the detailed sections if you get stuck. Remember that all input video clips must be the unprocessed, original MP4 (GoPro + VIRB) and FIT-files (VIRB). The so-called FIT-files mentioned throughout this manual are where the VIRB logs GPS-data and other kinds of telemetry during a recording session. These need to be matched to the corresponding video recording. GeoELAN will help with all of this, with the exception of annotating your data.
This section describes how GeoELAN can be used to geo-reference ELAN-annotations. Please refer to the detailed sections if you get stuck. Remember that while you can rename video files they must be the original ones from the SD-card. Converting video in any way will discard the telemetry prematurely. GeoELAN will help with almost everything, including locating files, with the exception of annotating your data.

Note that othe files than listed may also be generated, such as time series data and configuration, depending on settings.

// Note that some commands differ slightly between GoPro and VIRB.

The basic steps are:

// + Record video with a recent GoPro or VIRB.
+ Record video with a recent GoPro or insta360 X-series camera.
+ Use GeoELAN to automatically locate and join video clips and generate an ELAN-file for you.
+ Annotate spatially interesting sections in ELAN.
+ Use GeoELAN to geo-reference the annotations, resulting in annotated KML, GeoJSON, and GeoPackage files.

Input files (example file names, naming convention may differ sligtly depending on model):
+ *GoPro*:
  - `GH010026.MP4`, any clip in a recording session (remaining clips located automatically)
+ *insta360*:
  - `VID_20260601_143806_00_002.insv`, any clip in a recording session (remaining clips located automatically)
// + *VIRB*:
//   - `VIRB0001-1.MP4`, any clip in a recording session (remaining clips located automatically)
//   - FIT-file with corresponding GPS-data (located automatically)

Output files:
// + *GoPro + VIRB*:
+ *GoPro + insta360*:
  - KML, GeoJSON, and GeoPackage files with ELAN annotation content synchronised and mapped to the corresponding points as descriptions.
