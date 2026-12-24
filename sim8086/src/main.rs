use sim8086::Decoder;
use std::io::{BufReader, Read};
use std::fs::{File};

fn main() {
    let filename = std::env::args().skip(1).next().expect("USAGE: please enter a filename");
    let file = File::open(filename).unwrap();
    let bufreader = BufReader::new(file);
    let mut decoder = Decoder::new(bufreader.bytes(), 16);
    decoder.decode();
    println!("{decoder}");
}