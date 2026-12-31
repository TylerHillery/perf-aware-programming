use sim8086::{Cpu, Decoder};
use std::process::ExitCode;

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
    let mut args = std::env::args().skip(1);

    let first = args.next().ok_or("Usage: sim8086 [--exec] <filename>")?;

    let (execute, filename) = if first == "--exec" {
        let filename = args.next().ok_or("Usage: sim8086 --exec <filename>")?;

        (true, filename)
    } else {
        (false, first)
    };

    let bytes = std::fs::read(filename)?;

    if execute {
        let mut cpu = Cpu::new();

        while let Some(instruction) = cpu.step(&bytes)? {
            println!(
                "{instruction} ; ip:{:#x}->{:#x}",
                instruction.offset,
                cpu.ip(),
            );
        }

        println!();
        print!("{cpu}");
    } else {
        let mut decoder = Decoder::new(&bytes, 16);

        if let Err(error) = decoder.decode() {
            decoder.write_listing(&mut std::io::stderr().lock())?;

            return Err(error.into());
        }

        print!("{decoder}");
    }

    Ok(())
}
