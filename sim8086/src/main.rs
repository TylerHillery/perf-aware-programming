use sim8086::Decoder;
use std::{
    fs::File,
    io::{BufReader, Read},
    process::ExitCode,
};

fn main() -> ExitCode {
    match run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("Error: {error}");
            ExitCode::FAILURE
        }
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let filename = std::env::args()
        .nth(1)
        .ok_or("Usage: sim8086 <filename>")?;

    let file = File::open(filename)?;
    let reader = BufReader::new(file);

    let mut decoder = Decoder::new(reader.bytes(), 16);

    if let Err(error) = decoder.decode() {
        decoder.write_listing(&mut std::io::stderr().lock())?;

        return Err(error.into());
    }

    print!("{decoder}");

    Ok(())
}