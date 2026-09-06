#import "../lib.typ": infoblock

#pagebreak()

== Supported devices and telemetry

To geo-reference ELAN annotations a camera with a GPS module is required. GoPro cameras has one built-in, with the exception of Hero 12 Black, whereas insta360 360-cameras require the official GPS remote accessory. All supported devices log accelerometer and gyroscope (a.k.a. #link("https://en.wikipedia.org/wiki/Inertial_measurement_unit")[IMU]) data. Telemetry is embedded inside the video-files as binary data.

*GPS:*
- #link("https://gopro.com")[GoPro]: GoPro Hero 5, 6, 7, 8, 11, 13, Mission 1 series.
  - Max models may work but are untested.
  - Fusion may work but is untested.
- #link("https://www.insta360.com/")[insta360]: insta360 X4, X5 with the GPS remote accessory
  - insta360 cameras have no built-in GPS module, hence the need for either the #link("https://store.insta360.com/se/product/gps-action-remote?c=2156&from=accessory")[older] or the #link("https://store.insta360.com/se/product/gps-preview-remote-with-built-in-mic")[newer] GPS remote.
  - X2 has a different file layout and is currently not supported.
  - X3 is unknown due to lack of test data.
*IMU:*
- All supported devices with a GPS module
- insta360 X4, X5 without the GPS remote accessory
- GoPro Hero 12

#infoblock[
  *Note:* #link("https://www.garmin.com/en-US/p/522869/pn/010-01529-03")[Garmin VIRB Ultra 30] (#link("https://support.garmin.com/en-US/?partNumber=010-01529-03&tab=manuals")[documentation]) (*discontinued*) was previously supported but is temporarily removed. It may return as an option in the future, since the FIT-format is a common logging format for other devices, such as fitness watches.
]

== Requirements

 // - #link("https://www.garmin.com/en-US/p/522869/pn/010-01529-03")[Garmin VIRB Ultra 30] (#link("https://support.garmin.com/en-US/?partNumber=010-01529-03&tab=manuals")[documentation]) (*discontinued*)
+ #link("https://archive.mpi.nl/tla/elan")[ELAN] (#link("https://archive.mpi.nl/tla/elan/documentation")[documentation])
+ #link("https://www.ffmpeg.org")[FFmpeg] for concatenating video. Required only by the `cam2eaf` command.
+ #link("https://www.rust-lang.org")[Rust programming language toolchain]. Optional, only required when compiling GeoELAN from source.
+ #link("https://typst.app/open-source/")[Typst compiler]. Optional, only required when compiling GeoELAN from source.
