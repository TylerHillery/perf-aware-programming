use sim8086::Decoder;
use std::{
    fs::File,
    io::{BufReader, Read},
};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let filename = std::env::args()
        .nth(1)
        .ok_or("Usage: sim8086 <filename>")?;

    let file = File::open(filename)?;
    let bufreader = BufReader::new(file);

    let mut decoder = Decoder::new(bufreader.bytes(), 16);
    decoder.decode()?;

    print!("{decoder}");

    Ok(())
}