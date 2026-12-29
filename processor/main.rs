include!("graph.rs");

fn main() {
    let words: Vec<&str> = include_str!("graph.rs").lines().filter_map(|l| l.trim().strip_prefix("let ")?.split(' ').next()).collect();
    let mut state = std::collections::BTreeMap::<String, u64>::new();
    for event in std::io::stdin().lines() {
        let event = event.unwrap();
        let (thing, word) = event.split_once(' ').expect("a thing and a word");
        let place = words.iter().position(|w| *w == word.replace('-', "_")).expect("a word of the graph");
        *state.entry(thing.into()).or_default() |= 1 << place;
    }
    for (thing, words) in state { if !graph(words as u32, (words >> 32) as u32) { println!("{thing}") } }
}
