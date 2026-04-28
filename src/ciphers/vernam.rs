pub fn vernam(text: &str, key: &str) -> String {
    text.chars()
        .zip(key.chars())
        .map(|(t, k)| {
            if t.is_ascii_alphabetic() {
                let offset: u8 = if t.is_ascii_uppercase() { b'A' } else { b'a' };
                let t_idx: u8 = t.to_ascii_uppercase() as u8 - b'A';
                let k_idx: u8 = k.to_ascii_uppercase() as u8 - b'A';
                (offset + (t_idx ^ k_idx) % 26) as char
            } else {
                t
            }
        })
        .collect()
}