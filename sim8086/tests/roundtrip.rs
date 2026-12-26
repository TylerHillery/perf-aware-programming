use sim8086::Decoder;
use std::{
    fs::{self, File},
    io::{BufReader, Read},
    path::Path,
    process::Command,
};

fn assemble(source: &Path, output: &Path) -> datatest_stable::Result<()> {
    let result = Command::new("nasm")
        .arg("-f")
        .arg("bin")
        .arg(source)
        .arg("-o")
        .arg(output)
        .output()?;

    assert!(
        result.status.success(),
        "NASM failed for {}\n\nASSEMBLY:\n{}\n\nNASM ERRORS:\n{}",
        source.display(),
        fs::read_to_string(source)?,
        String::from_utf8_lossy(&result.stderr),
    );

    Ok(())
}

fn roundtrip(fixture: &Path) -> datatest_stable::Result<()> {
    let temp = tempfile::tempdir()?;
    let original = temp.path().join("original.bin");
    let decoded = temp.path().join("decoded.asm");
    let rebuilt = temp.path().join("rebuilt.bin");

    assemble(fixture, &original)?;

    let reader = BufReader::new(File::open(&original)?);
    let mut decoder = Decoder::new(reader.bytes(), 16);

    if let Err(error) = decoder.decode() {
        let mut listing = Vec::new();

        decoder.write_listing(&mut listing)?;

        panic!(
            "Decoding failed for {}\n\n\
            DECODED INSTRUCTIONS:\n{}\n\
            ERROR:\n{}",
            fixture.display(),
            String::from_utf8_lossy(&listing),
            error,
        );
    }

    fs::write(&decoded, format!("{decoder}\n"))?;

    assemble(&decoded, &rebuilt)?;

    assert_eq!(
        fs::read(&original)?,
        fs::read(&rebuilt)?,
        "Round-trip mismatch for {}\n\nFIXTURE:\n{}\n\nDECODED:\n{}",
        fixture.display(),
        fs::read_to_string(fixture)?,
        decoder,
    );

    Ok(())
}

datatest_stable::harness! {
    {
        test = roundtrip,
        root = "fixtures",
        pattern = r"\.asm$",
    }
}
