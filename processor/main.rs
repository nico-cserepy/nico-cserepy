include!("graph.rs");

fn main() {
    let mut state = std::collections::BTreeMap::<String, [u32; WORDS]>::new();
    for event in std::io::stdin().lines() {
        let event = event.unwrap();
        let (thing, word) = event.split_once(' ').expect("a thing and a word");
        let place = NAMES.iter().position(|w| *w == word.replace('-', "_")).expect("a word of the graph");
        state.entry(thing.into()).or_insert([0u32; WORDS])[place / 32] |= 1u32 << (place % 32);
    }
    for (thing, bits) in state { if !graph(&bits) { println!("{thing}") } }
}
