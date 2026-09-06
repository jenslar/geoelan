#import "../lib.typ": infoblock

#pagebreak()

== Install

+ Download the precompiled binary from https://github.com/jenslar/geoelan (see Releases).
+ Binaries are currently not digitally signed, meaning your operating system may complain.
  - To overcome this on macOS, do one of the following:
    - Run `xattr -cr PATH/TO/geoelan` to remove the quarantine flag.
    - Try to run GeoELAN once, then open system settings. Go to Privacy & Security. Scroll down to the Security section and click Open Anyway.

=== Compile and install from source

You can also compile GeoELAN from source. Depending on your operating system, this may require installing additional software, and some understanding of working in a terminal. The basic steps are:

1. Install #link("https://www.rust-lang.org")[the Rust programming language]
2. Get the GeoELAN source from https://github.com/jenslar/geoelan.
3. `cd geoelan` (you should be in the folder containing `Cargo.toml`)
4. `cargo build --release`
5. `cargo install --path .` (optional, makes `geoelan` #link("https://doc.rust-lang.org/cargo/commands/cargo-install.html")[a global command])
