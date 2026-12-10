//! Builds the smallest useful Minecraft handshake + status-request exchange.

use crate::varint;

/// Prefix a payload with its VarInt length, as the Minecraft TCP framing does.
pub fn frame(payload: &[u8]) -> Vec<u8> {
    let mut out = varint::encode(payload.len() as i32);
    out.extend_from_slice(payload);
    out
}

fn string(value: &str) -> Vec<u8> {
    let mut out = varint::encode(value.len() as i32);
    out.extend_from_slice(value.as_bytes());
    out
}

/// Handshake (next state = status) followed by a status request.
///
/// Frame 1: id 0x00, protocol, server address, port, next state 1
/// Frame 2: id 0x00 (status request)
pub fn status_handshake(host: &str, port: u16, protocol: i32) -> Vec<u8> {
    let mut handshake = Vec::new();
    handshake.push(0x00);
    handshake.extend(varint::encode(protocol));
    handshake.extend(string(host));
    handshake.extend_from_slice(&port.to_be_bytes());
    handshake.extend(varint::encode(1));

    let mut out = frame(&handshake);
    out.extend(frame(&[0x00]));
    out
}

/// Split a byte string into the frames described by their VarInt length prefixes.
pub fn split_frames(data: &[u8]) -> Result<Vec<&[u8]>, String> {
    let mut frames = Vec::new();
    let mut offset = 0usize;
    while offset < data.len() {
        let (length, used) = varint::decode(&data[offset..])?;
        if length < 0 {
            return Err("negative frame length".to_string());
        }
        offset += used;
        let end = offset
            .checked_add(length as usize)
            .ok_or_else(|| "frame length overflow".to_string())?;
        if end > data.len() {
            return Err(format!(
                "frame claims {} bytes but only {} remain",
                length,
                data.len() - offset
            ));
        }
        frames.push(&data[offset..end]);
        offset = end;
    }
    Ok(frames)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn handshake_has_two_frames() {
        let bytes = status_handshake("localhost", 25565, 767);
        let frames = split_frames(&bytes).expect("valid frames");
        assert_eq!(frames.len(), 2);
        assert_eq!(frames[0][0], 0x00);
        assert_eq!(frames[1], &[0x00]);
    }
}
