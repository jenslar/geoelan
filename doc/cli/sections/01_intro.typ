#import "../lib.typ": infoblock

#pagebreak()

= Introduction

#infoblock[
  Important: This manual is not yet fully updated for version 3.0.

  Flags and options, and device support have all changed.

  Please use the `--help` flag for each command to see what is available.
]

This is the manual for the command line version of GeoELAN.

GeoELAN geo-references time-aligned text-annotations of observed phenomena in audiovisual recordings, captured with recent GoPro or insta360 X-series cameras, see #link("https://doi.org/10.1080/13645579.2020.1763705")[Larsson et al 2021]. In other words, GeoELAN is used for annotating action camera GPS logs with the help of the free annotation tool #link("https://archive.mpi.nl/tla/elan")[ELAN@elan].

*GeoELAN is multi-functional command-line tool that can:*
// + *Geo-reference* ELAN-annotations of GoPro and VIRB footage (i.e. annotate GPS logs) and *generate annotated points, lines, or circles*.
+ *Geo-reference* ELAN-annotations of GoPro and insta360 X-series footage then *generate points or polylines* as #link("https://www.geopackage.org")[GeoPackage], #link("https://www.ogc.org/standards/kml/")[KML] and #link("https://geojson.org")[GeoJSON-files].
// + *Inspect* GoPro GPMF telemetry, insta360 X-series telemetry, or Garmin FIT-files.
+ *Inspect* GoPro and insta360 X-series telemetry.
+ *Locate, match and join* all relevant files that belong to the same recording session (joining requires FFmpeg)
+ *Generate an ELAN-file* with linked media, and optionally add geo-coordinates as an annotation tier and accelerometer, gyroscope data as a timeserires.

Any ELAN annotation - be it an on-site utterance, or a plant in view - can be geo-referenced as long as the GPS logged coordinates within the annotation's timespan. The nature of the workflow also means consultants not physically present at the the time of recording can evaluate and annotate sections to be geo-referenced post-collection. As the name implies, the annotation tool #link("https://archive.mpi.nl/tla/elan")[ELAN] plays a central role and is required to annotate events.

// Henceforth, "GoPro" refers to a GoPro Hero 5 Black - Hero13 Black, and "VIRB" to the Garmin VIRB Ultra 30.
Henceforth, "GoPro" refers to a GoPro Hero 5 Black - Hero11 Black, GoPro Hero 13 Black, and Mission 1, and "insta360" to insta360 X4, X5 360 cameras.
