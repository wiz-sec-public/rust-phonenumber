use std::env;
use std::fs::{self, File};
use std::io::BufReader;
use std::path::Path;

use bincode::Options;

#[path = "src/metadata/loader.rs"]
mod loader;

#[path = "src/error.rs"]
mod error;

fn main() {
    let pnm_path = "assets/PhoneNumberMetadata.xml";
    let metadata = loader::load(BufReader::new(
        File::open(pnm_path).expect("could not open metadata file"),
    ))
    .expect("failed to load metadata");
    println!("cargo:rerun-if-changed={pnm_path}");

    let database = bincode::options()
        .with_varint_encoding()
        .serialize(&metadata)
        .expect("failed to serialize database");
    let compressed =
        zstd::stream::encode_all(database.as_slice(), 19).expect("failed to compress database");
    fs::write(
        Path::new(&env::var("OUT_DIR").unwrap()).join("database.bin.zst"),
        compressed,
    )
    .expect("could not write database file");
}
