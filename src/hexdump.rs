//! A small hexdump renderer (no external crates).

pub fn hexdump(bytes: &[u8]) -> String {
    if bytes.is_empty() {
        return "(empty)\n".to_string();
    }

    let mut out = String::new();
    for (row, chunk) in bytes.chunks(16).enumerate() {
        let mut hex = String::new();
        let mut ascii = String::new();

        for (column, byte) in chunk.iter().enumerate() {
            hex.push_str(&format!("{:02x} ", byte));
            if column == 7 {
                hex.push(' ');
            }
            if byte.is_ascii_graphic() || *byte == b' ' {
                ascii.push(*byte as char);
            } else {
                ascii.push('.');
            }
        }

        out.push_str(&format!(
            "{:08x}  {:<49} |{}|\n",
            row * 16,
            hex,
            ascii
        ));
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn renders_offset_hex_and_ascii() {
        let rendered = hexdump(b"Minecraft");
        assert!(rendered.contains("4d 69 6e 65 63 72 61 66"));
        assert!(rendered.contains("|Minecraft|"));
    }
}
