= GeoELAN roadmap

- GUI version
- notarize macOS version
- GUI+CLI(web): local base maps: PMtiles and possibly Martin tile server (needs to be implemented in walkers-rs?)
- `eaf-rs`: add CV Eaf::new().with_cv(cv), link CV(.ecv): Eaf::with_ecv(path)
  - `cam2eaf`: link CV/ecv-file --ecv CV.ecv (or from csv?)
  - `inspect`: list CV, value: description
- change from `--geometry` to `--geometry`
- BUG: changing to geo data from sensor while downsample > 1 for plots displays nothing, resetting downsample works
