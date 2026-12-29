//! decoder: one block of columns in, a pack that Git can store out.
//! decoder < block | git index-pack --stdin --object-format=sha256
//! With a list of rows as arguments the pack holds only these objects.
use std::{collections::HashMap, io::*};

fn main() {
    let mut input = vec![];
    stdin().lock().read_to_end(&mut input).unwrap();
    let block: Vec<u32> = input.chunks(4).map(|c| u32::from_le_bytes(c.try_into().unwrap())).collect();
    let column = |i: usize| &block[block[4 + i] as usize..block[5 + i] as usize];
    let bytes = |i: usize| &input[block[4 + i] as usize * 4..block[5 + i] as usize * 4];
    let (hash, kind, first, goal, name, from, letters, start, text) = (column(0), column(1), column(2), column(4), column(5), column(6), bytes(7), column(8), bytes(9));
    let lost: HashMap<u32, &[u8]> = bytes(10).chunks(36).map(|c| (u32::from_le_bytes(c[..4].try_into().unwrap()), &c[4..])).collect();
    let part = |all: &[u32], i: usize| all[i] as usize..all[i + 1] as usize;

    let mut rows: Vec<usize> = std::env::args().skip(1).map(|a| a.parse().unwrap()).collect();
    if rows.is_empty() { rows = (0..kind.len()).collect() }
    let mut out = Pack { all: Sum::new(), door: BufWriter::new(stdout().lock()) };
    out.put(b"PACK\0\0\0\x02");
    out.put(&(rows.len() as u32).to_be_bytes());
    for i in rows {
        let body: Vec<u8> = if kind[i] == 2 {
            part(first, i).flat_map(|l| {
                let mut line = [&letters[part(from, name[l] as usize)], b"\0"].concat();
                match lost.get(&(l as u32)) { Some(hash) => line.extend(*hash), None => line.extend(hash[goal[l] as usize * 8..][..8].iter().flat_map(|w| w.to_be_bytes())) }
                line
            }).collect()
        } else { text[part(start, i)].to_vec() };
        let (mut size, mut head) = (body.len() >> 4, vec![(kind[i] as u8) << 4 | body.len() as u8 & 15]);
        while size > 0 { *head.last_mut().unwrap() |= 128; head.push(size as u8 & 127); size >>= 7 }
        // The body stands there as it is, in the form that allows text without compression.
        head.extend([0x78, 1]);
        out.put(&head);
        let last = body.len().div_ceil(65535).max(1);
        for n in 1..=last { let piece = &body[(n - 1) * 65535..body.len().min(n * 65535)]; let long = piece.len() as u16; out.put(&[&[(n == last) as u8][..], &long.to_le_bytes(), &(!long).to_le_bytes(), piece].concat()) }
        let (a, b) = body.chunks(5552).fold((1u32, 0u32), |(a, b), c| { let (a, b) = c.iter().fold((a, b), |(a, b), x| (a + *x as u32, b + a + *x as u32)); (a % 65521, b % 65521) });
        out.put(&(b << 16 | a).to_be_bytes());
    }
    let sum = std::mem::replace(&mut out.all, Sum::new()).end();
    out.door.write_all(&sum).unwrap();
}

struct Pack<W: Write> { all: Sum, door: W }
impl<W: Write> Pack<W> { fn put(&mut self, bytes: &[u8]) { self.all.add(bytes); self.door.write_all(bytes).unwrap() } }

/// SHA-256, because a pack ends with the hash of everything before.
struct Sum { state: [u32; 8], rest: Vec<u8>, size: u64 }
const K: [u32; 64] = [0x428a2f98,0x71374491,0xb5c0fbcf,0xe9b5dba5,0x3956c25b,0x59f111f1,0x923f82a4,0xab1c5ed5,0xd807aa98,0x12835b01,0x243185be,0x550c7dc3,0x72be5d74,0x80deb1fe,0x9bdc06a7,0xc19bf174,0xe49b69c1,0xefbe4786,0x0fc19dc6,0x240ca1cc,0x2de92c6f,0x4a7484aa,0x5cb0a9dc,0x76f988da,0x983e5152,0xa831c66d,0xb00327c8,0xbf597fc7,0xc6e00bf3,0xd5a79147,0x06ca6351,0x14292967,0x27b70a85,0x2e1b2138,0x4d2c6dfc,0x53380d13,0x650a7354,0x766a0abb,0x81c2c92e,0x92722c85,0xa2bfe8a1,0xa81a664b,0xc24b8b70,0xc76c51a3,0xd192e819,0xd6990624,0xf40e3585,0x106aa070,0x19a4c116,0x1e376c08,0x2748774c,0x34b0bcb5,0x391c0cb3,0x4ed8aa4a,0x5b9cca4f,0x682e6ff3,0x748f82ee,0x78a5636f,0x84c87814,0x8cc70208,0x90befffa,0xa4506ceb,0xbef9a3f7,0xc67178f2];
impl Sum {
    fn new() -> Sum { Sum { state: [0x6a09e667,0xbb67ae85,0x3c6ef372,0xa54ff53a,0x510e527f,0x9b05688c,0x1f83d9ab,0x5be0cd19], rest: vec![], size: 0 } }
    fn add(&mut self, bytes: &[u8]) {
        self.size += bytes.len() as u64;
        self.rest.extend(bytes);
        let whole = self.rest.len() / 64 * 64;
        for at in (0..whole).step_by(64) {
            let mut w = [0u32; 64];
            for i in 0..16 { w[i] = u32::from_be_bytes(self.rest[at + 4 * i..][..4].try_into().unwrap()) }
            for i in 16..64 { let (a, b) = (w[i - 15], w[i - 2]); w[i] = w[i - 16].wrapping_add(a.rotate_right(7) ^ a.rotate_right(18) ^ a >> 3).wrapping_add(w[i - 7]).wrapping_add(b.rotate_right(17) ^ b.rotate_right(19) ^ b >> 10) }
            let mut s = self.state;
            for i in 0..64 {
                let one = s[7].wrapping_add(s[4].rotate_right(6) ^ s[4].rotate_right(11) ^ s[4].rotate_right(25)).wrapping_add(s[4] & s[5] ^ !s[4] & s[6]).wrapping_add(K[i]).wrapping_add(w[i]);
                let two = (s[0].rotate_right(2) ^ s[0].rotate_right(13) ^ s[0].rotate_right(22)).wrapping_add(s[0] & s[1] ^ s[0] & s[2] ^ s[1] & s[2]);
                s = [one.wrapping_add(two), s[0], s[1], s[2], s[3].wrapping_add(one), s[4], s[5], s[6]];
            }
            for i in 0..8 { self.state[i] = self.state[i].wrapping_add(s[i]) }
        }
        self.rest.drain(..whole);
    }
    fn end(mut self) -> Vec<u8> {
        let bits = self.size * 8;
        let gap = (119 - self.rest.len() % 64) % 64;
        self.add(&[&[128][..], &vec![0; gap], &bits.to_be_bytes()].concat());
        self.state.iter().flat_map(|w| w.to_be_bytes()).collect()
    }
}
