#import "../lib.typ": infoblock

#pagebreak()

== Before you start

=== Practical advice

+ *Keep the original files*.
  - GeoELAN can only use unedited files, since these contain telemetry (GPS log, sensor data etc), and/or identifiers used for matching clips and synchronisation.
  - Pre-maturely *converting videos will discard both telemetry and identifiers*, which means there is no data for GeoELAN to work with.
  // - Low-resolution clips have a `.LRV` extension for GoPro, and `.GLV` for VIRB (these are normal MP4-files).
  - Low-resolution clips have a `.LRV` extension for GoPro, and insta360.
  - GeoELAN will automatically use low-resolution clips for linking in ELAN. Run `geoelan cam2eaf --link-high-res` to link high-resolution video instead.
+ *You can rename files*.
  // - GeoELAN does not use file name when matching files, as long as the file extension is either: `.MP4`, `.LRV`, `.GLV`, or `.FIT` (not case sensitive).
  - GeoELAN does not use file name when matching files, as long as the file extension is either: `.MP4`, `.LRV`, `.INSV` (not case sensitive).
  // - It's fine to change video file extension for low-resolution clips (`.LRV`, `.GLV`) to `.MP4` for quick access. These will still be correctly identified as low-resolution by GeoELAN.
  - It's fine to change video file extension for low-resolution clips (`.LRV`) to `.MP4` for quick access. These will still be correctly identified as low-resolution by GeoELAN.
+ *Data locations*:
  - *GoPro*: All telemetry is embedded inside the video-files.
  - *insta360*: All telemetry is embedded inside the video-files.
  // - *VIRB*: All telemetry, such as the GPS-log, is stored as a separate FIT-file.
+ *Keep all files on the microSD* unless you are absolutely certain which files are relevant.
  - *GoPro:* Keep files with the extensions:
    - `.MP4` (high-resolution video, telemetry)
    - `.LRV` (low-resolution video, telemetry)
  - *insta360:* Keep files with the extensions:
    - `.insv` (high-resolution video, telemetry)
    - `.lrv` (low-resolution video, telemetry)
  // - *VIRB:* Keep files with the extensions:
  //   - `.MP4` (high-resolution video)
  //   - `.GLV` (low-resolution video)
  //   - `.FIT` (telemetry)


=== Running GeoELAN

- This manual documents the command line version of GeoELAN.
- #link("https://www.ffmpeg.org")[FFmpeg] is required to concatenate clips. (`cam2eaf`)
- If you use macOS and GeoELAN does not run, see https://support.apple.com/en-us/HT202491 (GeoELAN will be notarised in an upcoming build).

=== Device compatibility

- GoPro: Only "main line" Hero cameras with GPS have been tested. Telemetry from Max and Fusion cameras may still work. However, these record 360 video with a projection that differs from insta360 X-series cameras, and it is currently unknown whether they will work with ELAN.
- insta360: Only X4 and X5 have been tested. X6 may work unless data layout or MP4 track layout changed. X3 may work, but it untested. X2 and earlier generated one MP4-file for each camera module and is currently unsupported.
// - Garmin: Only VIRB Ultra 30 has been tested extensively, but earlier VIRB models may still work.

=== GPS

GPS (or more generally GNSS - _Global Navigation Satellite System_) is reliant on having satellites in view. Ensure the device has acquired a satellite lock before you record. Depending on the model, some devices log nothing, whereas some log dummy coordinates until a lock has ben acquired.

Make sure the GPS is turned on and has acquired a satellite lock. This may take a couple of minutes or longer, especially if you have not used the camera for a while or have traveled far between uses.

==== Verifying satellite lock

It may be difficult to acquire a satellite lock and/or reliably log position in areas with heavy overhead vegetation or dense cities with tall buildings. Using a headstrap mount, instead of a cheststrap mount, sometimes helps.

If you have travelled far between uses, the cameras will need additional time to locate satellites. This may take anywhere between a few minutes up to half an hour depending on model, local conditions, and distance travelled since last use.

// - For *VIRB*, the GPS-icon should be steady, not blinking (it may log coordinates while the icon is still blinking, but do not rely on this being the norm).
- *GoPro:*, the GPS-icon should be white, not gray. The icon only shows under settings, not on the main screen. Mission 1 series display "locked" next to the GPS icon.
- *insta360:* The GPS-icon on the GPS remote should be steady, not blinking.

GoPro devices may log dummy coordinates if no lock has been acquired. GeoELAN will not use these.

#infoblock[
  To get an idea how well the GPS managed for GoPro cameras, run:

  `geoelan inspect --source PATH/TO/GOPRO.MP4 --gps`
]
// - *VIRB* seems not to log position at all until a satellite lock has been acquired.

==== GPS "quality"

GoPro logs GPS "quality" via two parameters: satellite lock level (No lock, 2D lock, 3D lock), and dilution of precision (how optimally satellites are spread out). insta360 only logs whether it has acquired a satellite lock or not.

=== Video

==== 360-video

insta360 X-series record an immersive 360 video by combining two camera modules. The raw, unprocessed video is projected in a sphere ("fish-eye lens"), and is _mostly_ a normal MP4-file. This MP4-file will contain two video tracks, one for each camera module.

To view the raw video you can use the free video player #link("https://www.videolan.org")[VLC]. Open the `insv` or `lrv`-file. For insta360 X4 and X5 this will open the first video track. In the "Video" menu select

==== Video codecs

Some operating systems may complain that the original clips can not be played back, since the required video codecs are not installed by default - usually H264 or H265/HEVC. Install #link("https://www.videolan.org")[VLC], which is free and works on all common operating systems.

=== Annotating in ELAN

- It is best to limit each kind of observed phenomena you wish to geo-reference to a single ELAN-tier, so...
- ...to keep e.g. place names and plant sightings within the same ELAN-file, make a separate tier for each (see the example walkthrough in the next section). Then you can just re-run GeoELAN on the same ELAN-file and select another tier to geo-reference, along with changing other output options as required.
