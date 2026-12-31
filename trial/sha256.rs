/// The first 32 bits of the fractional parts of the cube roots of the first 64 primes, from FIPS 180-4.
const ROOTS: [u32; 64] = [
    0x428a2f98, 0x71374491, 0xb5c0fbcf, 0xe9b5dba5, 0x3956c25b, 0x59f111f1, 0x923f82a4, 0xab1c5ed5, 0xd807aa98, 0x12835b01, 0x243185be, 0x550c7dc3, 0x72be5d74, 0x80deb1fe, 0x9bdc06a7, 0xc19bf174,
    0xe49b69c1, 0xefbe4786, 0x0fc19dc6, 0x240ca1cc, 0x2de92c6f, 0x4a7484aa, 0x5cb0a9dc, 0x76f988da, 0x983e5152, 0xa831c66d, 0xb00327c8, 0xbf597fc7, 0xc6e00bf3, 0xd5a79147, 0x06ca6351, 0x14292967,
    0x27b70a85, 0x2e1b2138, 0x4d2c6dfc, 0x53380d13, 0x650a7354, 0x766a0abb, 0x81c2c92e, 0x92722c85, 0xa2bfe8a1, 0xa81a664b, 0xc24b8b70, 0xc76c51a3, 0xd192e819, 0xd6990624, 0xf40e3585, 0x106aa070,
    0x19a4c116, 0x1e376c08, 0x2748774c, 0x34b0bcb5, 0x391c0cb3, 0x4ed8aa4a, 0x5b9cca4f, 0x682e6ff3, 0x748f82ee, 0x78a5636f, 0x84c87814, 0x8cc70208, 0x90befffa, 0xa4506ceb, 0xbef9a3f7, 0xc67178f2,
];

/// One more word of the message, from four earlier ones.
macro_rules! grow { ($w:ident) => { $w = ($w.1, $w.2, $w.3, $w.4, $w.5, $w.6, $w.7, $w.8, $w.9, $w.10, $w.11, $w.12, $w.13, $w.14, $w.15, late($w.14).wrapping_add($w.9).wrapping_add(early($w.1)).wrapping_add($w.0)); } }
/// One of the 64 steps. It uses the first word of the message that is left.
macro_rules! step { ($s:ident, $w:ident, $i:expr) => {
    let one = $s.7.wrapping_add(lower($s.4)).wrapping_add(choice($s.4, $s.5, $s.6)).wrapping_add(const { ROOTS[$i] }).wrapping_add($w.0);
    let two = upper($s.0).wrapping_add(majority($s.0, $s.1, $s.2));
    $s = (one.wrapping_add(two), $s.0, $s.1, $s.2, $s.3.wrapping_add(one), $s.4, $s.5, $s.6);
    grow!($w);
} }
macro_rules! steps { ($s:ident, $w:ident, $($i:literal)*) => { $( step!($s, $w, $i * 8); step!($s, $w, $i * 8 + 1); step!($s, $w, $i * 8 + 2); step!($s, $w, $i * 8 + 3); step!($s, $w, $i * 8 + 4); step!($s, $w, $i * 8 + 5); step!($s, $w, $i * 8 + 6); step!($s, $w, $i * 8 + 7); )* } }

/// Mixes one block of 64 bytes into a new state and gives all eight numbers of it, folded into one by exclusion.
/// So one wrong bit anywhere changes the answer.
#[unsafe(no_mangle)]
#[allow(unused_assignments)]
pub extern "C" fn block(a: u32, b: u32, c: u32, d: u32, e: u32, f: u32, g: u32, h: u32, i: u32, j: u32, k: u32, l: u32, m: u32, n: u32, o: u32, p: u32) -> u32 {
    let mut w = (a, b, c, d, e, f, g, h, i, j, k, l, m, n, o, p);
    let start = (0x6a09e667u32, 0xbb67ae85u32, 0x3c6ef372u32, 0xa54ff53au32, 0x510e527fu32, 0x9b05688cu32, 0x1f83d9abu32, 0x5be0cd19u32);
    let mut s = start;
    steps!(s, w, 0 1 2 3 4 5 6 7);
    s.0.wrapping_add(start.0) ^ s.1.wrapping_add(start.1) ^ s.2.wrapping_add(start.2) ^ s.3.wrapping_add(start.3) ^ s.4.wrapping_add(start.4) ^ s.5.wrapping_add(start.5) ^ s.6.wrapping_add(start.6) ^ s.7.wrapping_add(start.7)
}
