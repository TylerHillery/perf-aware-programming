use sim8086::{Cpu, Decoder, Register, Flags};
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

fn execution(fixture: &Path) -> datatest_stable::Result<()> {
    let temp = tempfile::tempdir()?;
    let binary = temp.path().join("program.bin");

    assemble(fixture, &binary)?;

    let reader = BufReader::new(File::open(&binary)?);
    let mut decoder = Decoder::new(reader.bytes(), 16);

    decoder.decode()?;

    let mut cpu = Cpu::new();

    for instruction in decoder.instructions() {
        cpu.execute(instruction)?;
    }

    let expected = match fixture.file_name().and_then(|name| name.to_str()) {
        Some("listing_0043_immediate_movs.asm") => [1, 2, 3, 4, 5, 6, 7, 8],

        Some("listing_0044_register_movs.asm") => [4, 3, 2, 1, 1, 2, 3, 4],

        Some("listing_0046_add_sub_cmp.asm") => [0, 57602, 3841, 0, 998, 0, 0, 0],

        _ => panic!("Missing expected register values"),
    };

    let registers = [
        Register::Ax,
        Register::Bx,
        Register::Cx,
        Register::Dx,
        Register::Sp,
        Register::Bp,
        Register::Si,
        Register::Di,
    ];

    for (reg, expected) in registers.into_iter().zip(expected) {
        assert_eq!(
            cpu.read_register(reg)?,
            expected,
            "Register {reg} mismatch for {}\n\n{cpu}",
            fixture.display(),
        );
    }
    let expected_flags = match fixture.file_name().and_then(|name| name.to_str()) {
        Some("listing_0046_add_sub_cmp.asm") => Flags {
            zero: true,
            sign: false,
        },

        _ => Flags::default(),
    };

    assert_eq!(cpu.flags(), expected_flags);

    Ok(())
}

datatest_stable::harness! {
    {
        test = roundtrip,
        root = "fixtures",
        pattern = r"\.asm$",
    },
    {
        test = execution,
        root = "fixtures",
        pattern = r"listing_004[346]_.*\.asm$",
    }
}
