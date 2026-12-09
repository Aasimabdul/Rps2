//! Stable FNV-1a 64-bit hashing for comparing emulator state across runs.
//!
//! This is a non-cryptographic hash. It detects accidental divergence between
//! repeated runs; it is not an integrity or identity proof. Use SHA-256 for
//! image identity.

/// FNV-1a 64-bit offset basis.
pub const FNV64_OFFSET_BASIS: u64 = 0xcbf2_9ce4_8422_2325;
/// FNV-1a 64-bit prime.
pub const FNV64_PRIME: u64 = 0x0000_0100_0000_01b3;

/// Incremental FNV-1a 64-bit hasher. Multi-byte integers are hashed
/// little-endian so results do not depend on host endianness.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Fnv1a64(u64);

impl Default for Fnv1a64 {
    fn default() -> Self {
        Self::new()
    }
}

impl Fnv1a64 {
    pub const fn new() -> Self {
        Self(FNV64_OFFSET_BASIS)
    }

    pub fn write_bytes(&mut self, bytes: &[u8]) {
        for byte in bytes {
            self.0 ^= u64::from(*byte);
            self.0 = self.0.wrapping_mul(FNV64_PRIME);
        }
    }

    pub fn write_u8(&mut self, value: u8) {
        self.write_bytes(&[value]);
    }

    pub fn write_u32(&mut self, value: u32) {
        self.write_bytes(&value.to_le_bytes());
    }

    pub fn write_u64(&mut self, value: u64) {
        self.write_bytes(&value.to_le_bytes());
    }

    pub const fn finish(&self) -> u64 {
        self.0
    }
}

/// Hash a byte slice in one call.
pub fn fnv1a64(bytes: &[u8]) -> u64 {
    let mut hasher = Fnv1a64::new();
    hasher.write_bytes(bytes);
    hasher.finish()
}

#[cfg(test)]
mod tests {
    use super::*;

    // Published FNV-1a 64-bit test vectors, re-derived with an independent
    // Python implementation.
    #[test]
    fn matches_published_fnv1a64_vectors() {
        assert_eq!(fnv1a64(b""), 0xcbf2_9ce4_8422_2325);
        assert_eq!(fnv1a64(b"a"), 0xaf63_dc4c_8601_ec8c);
        assert_eq!(fnv1a64(b"foobar"), 0x8594_4171_f739_67e8);
    }

    #[test]
    fn integer_writes_are_little_endian_byte_streams() {
        let mut by_int = Fnv1a64::new();
        by_int.write_u32(0x0403_0201);
        by_int.write_u64(0x0807_0605_0403_0201);
        assert_eq!(
            by_int.finish(),
            fnv1a64(&[1, 2, 3, 4, 1, 2, 3, 4, 5, 6, 7, 8])
        );
    }

    #[test]
    fn incremental_and_one_shot_hashing_agree() {
        let mut hasher = Fnv1a64::new();
        hasher.write_bytes(b"foo");
        hasher.write_u8(b'b');
        hasher.write_bytes(b"ar");
        assert_eq!(hasher.finish(), fnv1a64(b"foobar"));
    }
}
