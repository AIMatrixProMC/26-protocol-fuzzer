//! Protocol fuzzer vertical slice: build a framed status handshake, mutate it,
//! print hexdumps, and write reproducible samples to `out/`.
//!
//! Run with: cargo run -- sample [seed]

mod hexdump;
mod mutate;
mod packet;
mod varint;

use std::fs;
use std::path::Path;

const DEFAULT_SEED: u64 = 0x5eed_1234;

fn main() {
    if let Err(error) = run() {
        eprintln!("error: {error}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args: Vec<String> = std::env::args().collect();
    let command = args.get(1).map(String::as_str).unwrap_or("sample");

    match command {
        "sample" | "fuzz" => {
            let seed = match args.get(2) {
                Some(raw) => raw.parse::<u64>().map_err(|_| {
                    format!("seed must be an unsigned integer, got {raw:?}")
                })?,
                None => DEFAULT_SEED,
            };
            run_sample(seed)?;
        }
        "help" | "--help" | "-h" => print_help(),
        other => {
            eprintln!("unknown command: {other}");
            print_help();
            std::process::exit(2);
        }
    }
    Ok(())
}

fn run_sample(seed: u64) -> Result<(), Box<dyn std::error::Error>> {
    let base = packet::status_handshake("play.donutsmp.example", 25565, 767);

    println!("Protocol fuzzer — deterministic sample");
    println!("seed: {seed:#x}");
    println!("base packet: {} bytes", base.len());
    println!("{}", hexdump::hexdump(&base));

    match packet::split_frames(&base) {
        Ok(frames) => {
            let sizes: Vec<usize> = frames.iter().map(|frame| frame.len()).collect();
            println!("parsed {} frame(s), payload sizes: {:?}\n", frames.len(), sizes);
        }
        Err(error) => println!("could not parse base packet: {error}\n"),
    }

    let mutants = mutate::generate(&base, seed);
    let out_dir = Path::new("out");
    fs::create_dir_all(out_dir)?;

    let mut report = String::new();
    report.push_str(&format!("# protocol-fuzzer sample report\nseed: {seed:#x}\n"));
    report.push_str(&format!("base bytes: {}\n\n", base.len()));
    report.push_str("## base packet\n");
    report.push_str(&hexdump::hexdump(&base));

    for mutant in &mutants {
        let filename = format!("{}.bin", mutant.name);
        let path = out_dir.join(&filename);
        fs::write(&path, &mutant.bytes)?;

        println!("mutation: {} ({})", mutant.name, mutant.description);
        println!("wrote {} ({} bytes)", path.display(), mutant.bytes.len());
        println!("{}", hexdump::hexdump(&mutant.bytes));

        report.push_str(&format!("\n## {} — {}\n", mutant.name, mutant.description));
        report.push_str(&hexdump::hexdump(&mutant.bytes));
    }

    let report_path = out_dir.join("report.txt");
    fs::write(&report_path, report)?;
    println!("wrote {} mutant sample(s) plus report.txt to out/", mutants.len());
    println!("replay with: cargo run -- sample {seed}");
    Ok(())
}

fn print_help() {
    println!("protocol-fuzzer 0.1.0");
    println!();
    println!("USAGE:");
    println!("  cargo run -- sample [seed]");
    println!();
    println!("Builds a handshake + status request, applies byte-flip, truncate,");
    println!("length-lie, wrong-packet-id and varint-overflow mutations, prints a");
    println!("hexdump, and writes samples to ./out/.");
}
