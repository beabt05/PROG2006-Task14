use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <input_file>", args[0]);
        std::process::exit(1);
    }

    let content = fs::read_to_string(&args[1])
        .unwrap_or_else(|e| { eprintln!("Error reading file: {}", e); std::process::exit(1); });

    let counts: Vec<u32> = content
        .lines()
        .filter(|line| !line.trim().is_empty())
        .map(|line| {
            let parts: Vec<&str> = line.split_whitespace().collect();
            if parts.len() < 3 {
                eprintln!("Invalid line: '{}'", line);
                std::process::exit(1);
            }
            parts[2].parse::<u32>().unwrap_or_else(|_| {
                eprintln!("Invalid number on line: '{}'", line);
                std::process::exit(1);
            })
        })
        .collect();

    if counts.is_empty() {
        println!("0");
        return;
    }

    let max = *counts.iter().max().unwrap();
    let extra: u32 = counts.iter().map(|&c| max - c).sum();

    println!("{}", extra);
}
