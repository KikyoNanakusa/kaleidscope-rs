use std::fs::File;

use crate::lexer::Lexer;

mod ast;
mod codegen;
mod lexer;
mod parser;
mod token;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    if args.len() != 2 {
        eprintln!("Usage: {} <file>", args[0]);
        std::process::exit(1);
    }
    let path = &args[1];
    let contents = read_file(path).expect("Failed to read file");
    let mut lexer = Lexer::new(contents);
    let tokens = lexer.tokenize();
    for token in tokens {
        println!("{:?}", token);
    }
}

fn read_file(path: &str) -> Result<String, std::io::Error> {
    let mut file = File::open(path)?;
    let mut contents = String::new();
    std::io::Read::read_to_string(&mut file, &mut contents)?;
    Ok(contents)
}
