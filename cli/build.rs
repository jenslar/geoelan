//! Compile full manual typst -> pdf

use std::process::Command;
fn main() {
    println!("cargo:rerun-if-changed=../doc/cli/");
    Command::new("typst")
        .args(&[
            "compile",
            "../doc/cli/main.typ",
            "../doc/cli/geoelan.pdf",
        ])
        .output()
        .expect("(!) Failed to compile documentation. Is typst installed and in PATH?");
}
