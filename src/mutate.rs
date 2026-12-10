//! Deterministic, seeded mutation strategies for framed packets.

use crate::varint;

pub struct Mutant {
    pub name: String,
    pub description: String,
    pub bytes: Vec<u8>,
}

struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        Self {
            state: if seed == 0 { 0x9e37_79b9_7f4a_7c15 } else { seed },
        }
    }

    fn next(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }
}

/// Return a stable set of mutants for the same input + seed.
pub fn generate(base: &[u8], seed: u64) -> Vec<Mutant> {
    let mut rng = XorShift64::new(seed);
    let mut mutants = Vec::new();

    if base.is_empty() {
        return mutants;
    }

    // 1. Flip one bit at a random position.
    let mut flipped = base.to_vec();
    let index = (rng.next() as usize) % flipped.len();
    let bit = (rng.next() % 8) as u8;
    flipped[index] ^= 1 << bit;
    mutants.push(Mutant {
        name: "byte-flip".to_string(),
        description: format!("flipped bit {} of byte {}", bit, index),
        bytes: flipped,
    });

    // 2. Truncate at a random point, cutting the final frame in half.
    if base.len() > 1 {
        let cut = 1 + (rng.next() as usize % (base.len() - 1));
        mutants.push(Mutant {
            name: "truncate".to_string(),
            description: format!("truncated to {} of {} bytes", cut, base.len()),
            bytes: base[..cut].to_vec(),
        });
    }

    // 3. Keep the frame prefix but claim a longer length than is present.
    if let Ok((length, used)) = varint::decode(base) {
        let lie = length.saturating_add(16);
        let mut lying = varint::encode(lie);
        lying.extend_from_slice(&base[used..]);
        mutants.push(Mutant {
            name: "length-lie".to_string(),
            description: format!("frame header says {} bytes, actual frame is {} bytes", lie, length),
            bytes: lying,
        });
    }

    // 4. Rewrite the packet id of the first frame to an invalid value.
    if let Ok((length, used)) = varint::decode(base) {
        if length > 0 && used < base.len() {
            let mut wrong_id = base.to_vec();
            wrong_id[used] = 0x7f;
            mutants.push(Mutant {
                name: "wrong-packet-id".to_string(),
                description: "first frame packet id changed from 0x00 to 0x7f".to_string(),
                bytes: wrong_id,
            });
        }
    }

    // 5. Append an over-long VarInt to exercise decoders that trust the stream.
    let mut overlong = base.to_vec();
    overlong.extend(varint::overlong());
    mutants.push(Mutant {
        name: "varint-overflow".to_string(),
        description: "appended a six-byte VarInt (0xff x5, 0x7f)".to_string(),
        bytes: overlong,
    });

    mutants
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generation_is_deterministic() {
        let base = vec![0x03, 0x00, 0x01, 0x02];
        let a = generate(&base, 42);
        let b = generate(&base, 42);
        assert_eq!(a.len(), b.len());
        for (left, right) in a.iter().zip(b.iter()) {
            assert_eq!(left.name, right.name);
            assert_eq!(left.bytes, right.bytes);
        }
    }
}
