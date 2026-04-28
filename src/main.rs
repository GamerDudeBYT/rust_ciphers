use ciphers::{caesar, vigenere, vernam};
use std::io::{self, Write};

fn read_line(prompt: &str) -> String {
    print!("{} ", prompt);
    io::stdout().flush().unwrap();
    let mut input: String = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}

fn main() {
    let cipher: String = read_line("Choose cipher (caesar/vigenere/vernam): ");
    let text: String = read_line("Enter text: ");

    match cipher.as_str() {
        "caesar" => {
            let mode: String = read_line("Encrypt or decrypt? (e/d): ");
            let encrypt: bool = mode == "e";
            let shift: u8 = read_line("Enter shift (0-25): ").parse().unwrap();
            let result: String = caesar(&text, shift, encrypt);
            println!("Result: {}", result);
        }
        "vigenere" => {
            let mode: String = read_line("Encrypt or decrypt? (e/d): ");
            let encrypt: bool = mode == "e";
            let key: String = read_line("Enter key: ");
            let result: String = vigenere(&text, &key, encrypt);
            println!("Result: {}", result);
        }
        "vernam" => {
            let key: String = read_line("Enter key (must be same length as text): ");
            let result: String = vernam(&text, &key);
            println!("Result: {}", result);
        }
        _ => println!("Unknown cipher!")
    }
}