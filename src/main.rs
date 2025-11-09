use std::io::Cursor;

use tar::Archive;

fn main() {
    let buffer = std::fs::read("eio-1.3.tar").unwrap();
    let reader = Cursor::new(buffer);
    let mut archive = Archive::new(reader);

    let entries = archive.entries().unwrap();

    for entry in entries.flat_map(|i| i.ok()) {
        println!(
            "{:?} {} {:?}",
            entry.path(),
            entry.path().unwrap().is_dir(),
            entry.header().mode(),
        );
    }
}
