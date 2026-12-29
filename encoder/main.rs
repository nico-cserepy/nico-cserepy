//! encoder: the objects of a Git repository in, one block of columns out.
//! git cat-file --batch --batch-all-objects | encoder > block
//! A browser gets the same program with `rustc --crate-type cdylib --target wasm32-unknown-unknown`. It then has no way out but two functions.
use std::{collections::{HashMap, HashSet}, io::*};

/// The device gives this number to a link whose goal is not in the block.
const NONE: u32 = u32::MAX;

pub fn main() {
    let mut input = vec![];
    stdin().lock().read_to_end(&mut input).unwrap();
    stdout().lock().write_all(&encode(&input)).unwrap();
}
/// Room for the things that somebody hands in.
#[unsafe(no_mangle)]
pub extern "C" fn room(size: usize) -> *mut u8 { Vec::leak(vec![0; size]).as_mut_ptr() }
/// The block for the things in this room. The first number says how many bytes it has and the block follows.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn block(from: *const u8, size: usize) -> *const u8 {
    let block = encode(unsafe { std::slice::from_raw_parts(from, size) });
    Vec::leak([&(block.len() as u32).to_le_bytes()[..], &block].concat()).as_ptr()
}
fn encode(input: &[u8]) -> Vec<u8> {
    let mut objects: Vec<([u8; 32], u32, &[u8])> = vec![];
    let mut at = 0;
    while at < input.len() {
        let end = at + input[at..].iter().position(|b| *b == b'\n').unwrap();
        let head: Vec<&str> = std::str::from_utf8(&input[at..end]).unwrap().split(' ').collect();
        let size: usize = head[2].parse().unwrap();
        let kind = ["commit", "tree", "blob", "tag"].iter().position(|k| *k == head[1]).unwrap() as u32 + 1;
        let hash = std::array::from_fn(|i| u8::from_str_radix(&head[0][2 * i..2 * i + 2], 16).unwrap());
        objects.push((hash, kind, &input[end + 1..end + 1 + size]));
        at = end + size + 2;
    }
    let hex = |text: &[u8]| -> Vec<u8> { text.chunks(2).map(|p| u8::from_str_radix(std::str::from_utf8(p).unwrap(), 16).unwrap()).collect() };

    // The place of a thing is the moment at which it arrived. Everything to which it leads arrives before it, so each link points back and no place ever changes.
    let objects = arrival(&objects, |o| links(o.1, o.2, &hex).into_iter().map(|l| l.1).collect());
    let row: HashMap<&[u8], u32> = objects.iter().enumerate().map(|(i, o)| (&o.0[..], i as u32)).collect();
    let find = |hash: &[u8]| row.get(hash).copied().unwrap_or(NONE);

    // Each link has a source and a goal and a name, and each different name is stored once.
    let mut names: HashMap<Vec<u8>, u32> = HashMap::new();
    let (mut from, mut letters) = (vec![0u32], vec![]);
    let (mut first, mut all): (Vec<u32>, Vec<[u32; 3]>) = (vec![0], vec![]);
    let (mut start, mut text): (Vec<u32>, Vec<u8>) = (vec![0], vec![]);
    let mut lost: Vec<u8> = vec![];
    for (i, (_, kind, body)) in objects.iter().enumerate() {
        for (name, hash) in links(*kind, body, &hex) {
            let goal = find(&hash);
            if goal == NONE { lost.extend((all.len() as u32).to_le_bytes()); lost.extend(&hash) }
            let next = names.len() as u32;
            let number = *names.entry(name.to_vec()).or_insert_with(|| { letters.extend(name); from.push(letters.len() as u32); next });
            all.push([i as u32, goal, number]);
        }
        if *kind != 2 { text.extend(*body) }
        first.push(all.len() as u32);
        start.push(text.len() as u32);
    }

    let words = |bytes: &[u8]| -> Vec<u32> { bytes.chunks(4).map(|c| { let mut w = [0; 4]; w[..c.len()].copy_from_slice(c); u32::from_le_bytes(w) }).collect() };
    let columns: Vec<Vec<u32>> = vec![
        objects.iter().flat_map(|o| o.0.chunks(4).map(|c| u32::from_be_bytes(c.try_into().unwrap())).collect::<Vec<_>>()).collect(),
        objects.iter().map(|o| o.1).collect(),
        first,
        all.iter().map(|l| l[0]).collect(),
        all.iter().map(|l| l[1]).collect(),
        all.iter().map(|l| l[2]).collect(),
        from, words(&letters), start, words(&text), words(&lost),
    ];
    // The head says how many objects and links there are and where each column begins.
    let mut head = vec![objects.len() as u32, all.len() as u32, names.len() as u32, columns.len() as u32];
    let mut place = head.len() + columns.len() + 1;
    for column in &columns { head.push(place as u32); place += column.len() }
    head.push(place as u32);
    head.iter().chain(columns.iter().flatten()).flat_map(|word| word.to_le_bytes()).collect()
}

/// The names and goals of a thing: the lines of a tree, or the tree and the parents of a commit.
fn links<'a>(kind: u32, body: &'a [u8], hex: &dyn Fn(&[u8]) -> Vec<u8>) -> Vec<(&'a [u8], Vec<u8>)> {
    let mut found = vec![];
    if kind == 2 {
        let mut rest = body;
        while !rest.is_empty() { let end = rest.iter().position(|b| *b == 0).unwrap(); found.push((&rest[..end], rest[end + 1..end + 33].to_vec())); rest = &rest[end + 33..] }
    }
    if kind == 1 { for line in body.split(|b| *b == b'\n').take_while(|l| l.starts_with(b"tree ") || l.starts_with(b"parent ")) { let at = line.iter().position(|b| *b == b' ').unwrap(); found.push((&line[..at], hex(&line[at + 1..]))) } }
    found
}
/// The same things in an order in which each one stands after everything to which it leads.
fn arrival<'a>(objects: &[([u8; 32], u32, &'a [u8])], goals: impl Fn(&([u8; 32], u32, &'a [u8])) -> Vec<Vec<u8>>) -> Vec<([u8; 32], u32, &'a [u8])> {
    let at: HashMap<&[u8], usize> = objects.iter().enumerate().map(|(i, o)| (&o.0[..], i)).collect();
    let (mut seen, mut order) = (HashSet::new(), vec![]);
    for i in 0..objects.len() {
        let mut open = vec![(i, false)];
        while let Some((i, ready)) = open.pop() {
            if ready { order.push(objects[i]); continue }
            if !seen.insert(i) { continue }
            open.push((i, true));
            // The last one comes first, so a commit waits for its parents and only then for its own tree.
            open.extend(goals(&objects[i]).iter().filter_map(|g| at.get(&g[..]).map(|g| (*g, false))));
        }
    }
    order
}
