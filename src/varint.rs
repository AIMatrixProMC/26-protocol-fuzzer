//! Minecraft VarInt encoding/decoding, implemented with the standard library only.

/// Encode an i32 as a Minecraft VarInt (LEB128, little-endian groups of 7 bits).
pub fn encode(value: i32) -> Vec<u8> {
    let mut remaining = value as u32;
    let mut out = Vec::with_capacity(5);
    loop {
        let mut byte = (remaining & 0x7f) as u8;
        remaining >>= 7;
        if remaining != 0 {
            byte |= 0x80;
        }
        out.push(byte);
        if remaining == 0 {
            break;
        }
    }
    out
}

/// Decode a VarInt from the front of `bytes`. Returns the value and bytes consumed.
pub fn decode(bytes: &[u8]) -> Result<(i32, usize), String> {
    let mut value: u32 = 0;
    for (index, byte) in bytes.iter().take(5).enumerate() {
        value |= ((byte & 0x7f) as u32) << (index * 7);
        if byte & 0x80 == 0 {
            return Ok((value as i32, index + 1));
        }
    }
    if bytes.len() < 5 {
        Err("truncated varint".to_string())
    } else {
        Err("varint longer than 5 bytes".to_string())
    }
}

/// A deliberately malformed, over-long VarInt used by the mutation engine.
pub fn overlong() -> Vec<u8> {
    vec![0xff, 0xff, 0xff, 0xff, 0xff, 0x7f]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn round_trips_small_values() {
        for value in [0, 1, 2, 127, 128, 255, 300, 767, 25565, 2_147_483_647] {
            let encoded = encode(value);
            let (decoded, used) = decode(&encoded).expect("valid varint");
            assert_eq!(decoded, value);
            assert_eq!(used, encoded.len());
        }
    }

    #[test]
    fn rejects_truncated_value() {
        assert!(decode(&[0x80]).is_err());
    }
}
