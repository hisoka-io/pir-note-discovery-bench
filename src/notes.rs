//! The synthetic note database: record `k` is a fixed-width byte string drawn from SplitMix64, so any
//! record can be regenerated from its index and checked after retrieval without storing the database twice.

const DOMAIN: u64 = 0x6e6f_7465_2d64_6273;

fn splitmix64(mut z: u64) -> u64 {
    z = z.wrapping_add(0x9e37_79b9_7f4a_7c15);
    z = (z ^ (z >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    z = (z ^ (z >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    z ^ (z >> 31)
}

/// Byte `j` of record `k`.
#[inline]
pub fn byte(k: u64, j: usize) -> u8 {
    let word = splitmix64(DOMAIN ^ k.wrapping_mul(0x1_0000_0001) ^ ((j / 8) as u64).rotate_left(40));
    (word >> (8 * (j % 8))) as u8
}

pub fn record(k: u64, len: usize) -> Vec<u8> {
    (0..len).map(|j| byte(k, j)).collect()
}

/// Element `e` of record `k` when the record is cut into little-endian `bits`-bit elements; bits past the
/// record's end read as zero.
#[inline]
pub fn element(k: u64, rec_bytes: usize, bits: u32, e: usize) -> u32 {
    let start = e * bits as usize;
    let mut v = 0u32;
    for b in 0..bits as usize {
        let bit = start + b;
        let j = bit / 8;
        if j >= rec_bytes {
            break;
        }
        v |= u32::from((byte(k, j) >> (bit % 8)) & 1) << b;
    }
    v
}

/// Inverse of [`element`]: reassemble `rec_bytes` bytes from consecutive `bits`-bit elements.
pub fn from_elements(elems: &[u32], rec_bytes: usize, bits: u32) -> Vec<u8> {
    let mut out = vec![0u8; rec_bytes];
    for (e, &v) in elems.iter().enumerate() {
        for b in 0..bits as usize {
            let bit = e * bits as usize + b;
            let j = bit / 8;
            if j >= rec_bytes {
                break;
            }
            out[j] |= (((v >> b) & 1) as u8) << (bit % 8);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elements_round_trip() {
        for bits in [8u32, 9, 10] {
            let rec: usize = 736;
            let n_el = (rec * 8).div_ceil(bits as usize);
            let elems: Vec<u32> = (0..n_el).map(|e| element(42, rec, bits, e)).collect();
            assert!(elems.iter().all(|&v| v < (1 << bits)));
            assert_eq!(from_elements(&elems, rec, bits), record(42, rec));
        }
    }

    #[test]
    fn records_differ() {
        assert_ne!(record(1, 64), record(2, 64));
    }
}
