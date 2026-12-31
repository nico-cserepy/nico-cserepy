//! Reads the code of each accepted page from Git and hands the same lines to all three languages.
use std::{env, fs, path::Path, process::Command};

/// The pages that a program may be built from, in the order in which they build on each other.
const PAGES: [&str; 6] = ["addition", "conjunction", "exclusion", "disjunction", "shift", "rotation"];

fn page(at: &str, word: &str) -> String {
    let out = Command::new("git").args(["show", &format!("{at}:{word}/code/0")]).output().unwrap();
    assert!(out.status.success(), "{word} has no code at {at}");
    String::from_utf8(out.stdout).unwrap()
}

/// The value of one line of an `atom!`, such as `wasm: i32.add,`.
fn line<'a>(block: &'a str, name: &str) -> &'a str {
    let found = block.lines().find_map(|l| l.trim().strip_prefix(name)?.strip_prefix(": "));
    found.unwrap_or_else(|| panic!("no {name}: in {block}")).trim_end_matches(',')
}

fn main() {
    println!("cargo:rerun-if-env-changed=AT");
    println!("cargo:rerun-if-changed=sha256.rs");
    let at = env::var("AT").unwrap_or("HEAD".into());
    let out = env::var("OUT_DIR").unwrap();
    let out = Path::new(&out);
    let mut atoms = String::from("&[\n");
    for word in PAGES {
        for block in page(&at, word).split("atom! {").skip(1) {
            let [rust, wasm, wgsl, case] = ["rust", "wasm", "wgsl", "case"].map(|n| line(block, n));
            assert_eq!(line(block, "facet"), "(a: u32, b: u32) -> u32", "{word} has another facet than this trial can ask");
            let (input, answer) = case.split_once(" => ").unwrap();
            atoms += &format!("Atom {{ word: {word:?}, rust: |a: u32, b: u32| -> u32 {{ {rust} }}, wasm: {wasm:?}, wgsl: {wgsl:?}, case: ({input}, {answer}) }},\n");
        }
    }
    fs::write(out.join("atoms.rs"), atoms + "]").unwrap();
    // The seven functions of the page `hash` are Rust and WGSL at the same time.
    let hash = page(&at, "hash");
    fs::write(out.join("hash.rs"), &hash).unwrap();
    let guest = format!("#![no_std]\n#![allow(unused_parens)]\n#[panic_handler] fn stop(_: &core::panic::PanicInfo) -> ! {{ loop {{}} }}\n{hash}\n{}", fs::read_to_string("sha256.rs").unwrap());
    fs::write(out.join("guest.rs"), guest).unwrap();
    let done = Command::new(env::var("RUSTC").unwrap()).current_dir(out).args("--edition=2024 --target=wasm32-unknown-unknown --crate-type=cdylib -Cpanic=abort -Copt-level=3 -Cstrip=symbols guest.rs -o guest.wasm".split(' ')).status();
    assert!(done.unwrap().success());
}
