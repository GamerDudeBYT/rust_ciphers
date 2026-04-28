pub fn vigenere(text: &str, key: &str, encrypt: bool) -> String {
    let key: Vec<u8> = key
        .chars()
        .filter(|c: &char| c.is_ascii_alphabetic())
        .map(|c: char| c.to_ascii_lowercase() as u8 - b'a')
        .collect();

    let mut key_index: usize = 0;
    
    text.chars().map(|c: char| {
        if c.is_ascii_alphabetic() {
            let offset: u8 = if c.is_ascii_uppercase() { b'A' } else { b'a' };
            let shift: u8 = key[key_index % key.len()];
            key_index += 1;

            let shifted = if encrypt {
                (c as u8 - offset + shift) % 26 + offset
            } else {
                (c as u8 - offset + 26 - shift % 26) % 26 + offset
            };

            shifted as char
        } else {
            c
        }
    }).collect()
}