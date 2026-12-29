//! Prints random lines of a file, in the order of the file. It reads it twice and stores
//! only one line at a time.
//!
//! ```sh
//! cargo run --release --example lines 5 Cargo.lock
//! ```
use picks::PicksExt;
use std::error::Error;
use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() -> Result<(), Box<dyn Error>> {
    let mut args = std::env::args().skip(1);
    let amount = args.next().unwrap_or("5".into()).parse()?;
    let path = args.next().unwrap_or("Cargo.toml".into());

    let open = || File::open(&path).map(BufReader::new);
    let total = open()?.lines().count();
    for line in open()?.lines().picks(amount, total, rand::rng())? {
        println!("{}", line?);
    }
    Ok(())
}
