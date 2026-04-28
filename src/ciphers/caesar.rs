pub fn caesar(text: &str, shift: u8, encrypt: bool) -> String {
    text.chars().map(|c: char| {
        if c.is_ascii_alphabetic() {
            let base: u8 = if c.is_ascii_uppercase() { b'A' } else { b'a' };
            let shifted = if encrypt {
                (c as u8 - base + shift) % 26 + base
            } else {
                (c as u8 - base + 26 - shift % 26) % 26 + base
            };
            shifted as char
        } else {
            c
        }
    }).collect()
}