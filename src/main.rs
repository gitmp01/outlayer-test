use rand::Rng;
use serde::{Deserialize, Serialize};
use std::io::{self, Read};

// Input structure from stdin
#[derive(Deserialize)]
struct Input {
    min: u32,
    max: u32,
}

// Output structure to stdout
#[derive(Serialize)]
struct Output {
    random_number: u32,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Read JSON from stdin
    let mut input_string = String::new();
    io::stdin().read_to_string(&mut input_string)?;
    let input: Input = serde_json::from_str(&input_string)?;

    // Generate TRUE random number (impossible on-chain!)
    let mut rng = rand::thread_rng();
    let random_number = rng.gen_range(input.min..=input.max);

    // Output JSON to stdout
    let output = Output { random_number };
    print!("{}", serde_json::to_string(&output)?);
    Ok(())
}
