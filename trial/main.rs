//! Runs the code of the pages: each atom in Rust, in WebAssembly and on the graphics card, and then a whole SHA-256 that is built from nothing else.
//!
//! Call it from this folder on a Mac: `cargo +1.98.0 run --release --locked`. It needs the target `wasm32-unknown-unknown` of Rust.
//! It reads the pages from the commit that is checked out, or from the one that the variable `AT` names.
//! A new atom needs its word in `PAGES` in `build.rs` and its instruction in `name` below.
use std::collections::{BTreeMap, BTreeSet};
use wasmparser::{Operator, Parser, Payload};
use wasmtime::{Engine, Instance, Module, Store};
use wgpu::*;

struct Atom { word: &'static str, rust: fn(u32, u32) -> u32, wasm: &'static str, wgsl: &'static str, case: (u32, u32, u32) }
const ATOMS: &[Atom] = include!(concat!(env!("OUT_DIR"), "/atoms.rs"));
const GUEST: &[u8] = include_bytes!(concat!(env!("OUT_DIR"), "/guest.wasm"));
const HASH: &str = include_str!(concat!(env!("OUT_DIR"), "/hash.rs"));
/// All numbers in which something usually goes wrong: around zero, around each power of two and at the end.
fn corners() -> Vec<u32> { let mut all: Vec<u32> = (0..32).flat_map(|n| [(1u32 << n) - 1, 1 << n, (1 << n) + 1]).chain([u32::MAX - 1, u32::MAX, 0x5555_5555, 0xaaaa_aaaa]).collect(); all.sort(); all.dedup(); all }
/// Numbers that look random and are the same in every run.
fn noise(seed: &mut u64) -> u32 { *seed ^= *seed << 13; *seed ^= *seed >> 7; *seed ^= *seed << 17; (*seed >> 16) as u32 }

struct Card { device: Device, queue: Queue }
impl Card {
    fn open() -> Self {
        let instance = Instance_::new(InstanceDescriptor { backends: Backends::METAL, ..InstanceDescriptor::new_without_display_handle() });
        let adapter = pollster::block_on(instance.request_adapter(&Default::default())).unwrap();
        assert_ne!(adapter.get_info().device_type, DeviceType::Cpu);
        let (device, queue) = pollster::block_on(adapter.request_device(&Default::default())).unwrap();
        Self { device, queue }
    }
    /// Gives one number for each group of `width` input numbers. `body` holds `fn ask(at: u32) -> u32`, which reads the numbers from `given[at]` on.
    fn run(&self, body: &str, width: usize, given: &[u32]) -> Vec<u32> {
        let count = given.len() / width;
        let text = format!("@group(0) @binding(0) var<storage, read> given: array<u32>;\n@group(0) @binding(1) var<storage, read_write> answer: array<u32>;\n{body}\n@compute @workgroup_size(64) fn main(@builtin(global_invocation_id) id: vec3u) {{ if id.x < arrayLength(&answer) {{ answer[id.x] = ask(id.x * {width}u); }} }}");
        let module = self.device.create_shader_module(ShaderModuleDescriptor { label: None, source: ShaderSource::Wgsl(text.into()) });
        let pipeline = self.device.create_compute_pipeline(&ComputePipelineDescriptor { label: None, layout: None, module: &module, entry_point: Some("main"), compilation_options: Default::default(), cache: None });
        let buffer = |size: usize, usage| self.device.create_buffer(&BufferDescriptor { label: None, size: size as u64 * 4, usage, mapped_at_creation: false });
        use BufferUsages as U;
        let (input, output, back) = (buffer(given.len(), U::STORAGE | U::COPY_DST), buffer(count, U::STORAGE | U::COPY_SRC), buffer(count, U::COPY_DST | U::MAP_READ));
        self.queue.write_buffer(&input, 0, bytemuck::cast_slice(given));
        let group = self.device.create_bind_group(&BindGroupDescriptor { label: None, layout: &pipeline.get_bind_group_layout(0), entries: &[BindGroupEntry { binding: 0, resource: input.as_entire_binding() }, BindGroupEntry { binding: 1, resource: output.as_entire_binding() }] });
        let mut encoder = self.device.create_command_encoder(&Default::default());
        { let mut pass = encoder.begin_compute_pass(&Default::default()); pass.set_pipeline(&pipeline); pass.set_bind_group(0, &group, &[]); pass.dispatch_workgroups((count as u32).div_ceil(64), 1, 1); }
        encoder.copy_buffer_to_buffer(&output, 0, &back, 0, count as u64 * 4);
        self.queue.submit([encoder.finish()]);
        back.slice(..).map_async(MapMode::Read, |r| r.unwrap());
        self.device.poll(PollType::wait_indefinitely()).unwrap();
        bytemuck::cast_slice(&back.slice(..).get_mapped_range().unwrap()).to_vec()
    }
}
use wgpu::Instance as Instance_;

/// The body of an atom in a shader: its line from the page, with `a` and `b` as names of the two inputs.
fn shader(wgsl: &str) -> String { format!("fn ask(at: u32) -> u32 {{ let a = given[at]; let b = given[at + 1u]; return {wgsl}; }}") }

/// The name of a step in the text form of WebAssembly, for the steps that take two integers of 32 bits.
fn name(op: &Operator) -> Option<&'static str> {
    Some(match op { Operator::I32Add => "i32.add", Operator::I32And => "i32.and", Operator::I32Xor => "i32.xor", Operator::I32Or => "i32.or", Operator::I32Shl => "i32.shl", Operator::I32ShrU => "i32.shr_u", Operator::I32Rotl => "i32.rotl", _ => return None })
}
/// Turns the exported function into WGSL. Constants and local variables are only places for numbers. Every step that calculates has to come from a page.
fn translate(wasm: &[u8], atoms: &[&Atom]) -> Result<(String, BTreeMap<&'static str, usize>), String> {
    let lines: BTreeMap<&str, &&Atom> = atoms.iter().map(|a| (a.wasm, a)).collect();
    let (mut out, mut used, mut stack, mut next) = (String::from("fn ask(at: u32) -> u32 {\n"), BTreeMap::new(), Vec::<String>::new(), 0);
    for n in 0..16 { out += &format!("var l{n} = given[at + {n}u];\n"); }
    let mut bodies = 0;
    for part in Parser::new(0).parse_all(wasm) {
        let Payload::CodeSectionEntry(body) = part.map_err(|e| e.to_string())? else { continue };
        bodies += 1;
        if bodies > 1 { return Err("more than one function is left".into()) }
        let mut n = 16;
        for l in body.get_locals_reader().unwrap() { let (count, _) = l.unwrap(); for _ in 0..count { out += &format!("var l{n} = 0u;\n"); n += 1 } }
        for op in body.get_operators_reader().unwrap() {
            let op = op.unwrap();
            let mut keep = |out: &mut String, text: String| { next += 1; *out += &format!("let v{next} = {text};\n"); format!("v{next}") };
            match &op {
                Operator::LocalGet { local_index: n } => { let v = keep(&mut out, format!("l{n}")); stack.push(v) }
                Operator::LocalSet { local_index: n } => out += &format!("l{n} = {};\n", stack.pop().unwrap()),
                Operator::LocalTee { local_index: n } => out += &format!("l{n} = {};\n", stack.last().unwrap()),
                Operator::I32Const { value } => stack.push(format!("{}u", *value as u32)),
                Operator::End => {}
                _ => {
                    let step = name(&op).ok_or(format!("no page explains {op:?}"))?;
                    let atom = lines.get(step).ok_or(format!("no page explains {step}"))?;
                    let (b, a) = (stack.pop().unwrap(), stack.pop().unwrap());
                    *used.entry(atom.word).or_insert(0) += 1;
                    let v = keep(&mut out, put(atom.wgsl, &a, &b));
                    stack.push(v);
                }
            }
        }
    }
    Ok((out + &format!("return {};\n}}", stack.pop().unwrap()), used))
}
/// Writes the two inputs into the line of a page, wherever `a` and `b` stand alone.
fn put(line: &str, a: &str, b: &str) -> String {
    line.split(' ').map(|w| { let bare = w.trim_matches(['(', ')']); match bare { "a" => w.replace('a', a), "b" => w.replace('b', b), _ => w.into() } }).collect::<Vec<_>>().join(" ")
}

fn atoms(card: &Card) {
    let (list, mut seed) = (corners(), 0x1873_b132_bc32_48f1);
    let mut given: Vec<u32> = list.iter().flat_map(|a| list.iter().flat_map(|b| [*a, *b])).collect();
    for _ in 0..1_000_000 { given.push(noise(&mut seed)); let b = noise(&mut seed); given.push(b) }
    let engine = Engine::default();
    for (at, atom) in ATOMS.iter().enumerate() {
        let (a, b, answer) = atom.case;
        assert_eq!((atom.rust)(a, b), answer, "the example on the page {} is wrong", atom.word);
        let wat = format!("(module (func (export \"f\") (param i32 i32) (result i32) local.get 0 local.get 1 {}))", atom.wasm);
        let mut store = Store::new(&engine, ());
        let f = Instance::new(&mut store, &Module::new(&engine, wat::parse_str(wat).unwrap()).unwrap(), &[]).unwrap().get_typed_func::<(i32, i32), i32>(&mut store, "f").unwrap();
        let drawn = card.run(&shader(atom.wgsl), 2, &given);
        for (pair, drawn) in given.chunks(2).zip(&drawn) {
            let native = (atom.rust)(pair[0], pair[1]);
            assert_eq!(native, f.call(&mut store, (pair[0] as i32, pair[1] as i32)).unwrap() as u32, "{} {pair:?} in WebAssembly", atom.word);
            assert_eq!(native, *drawn, "{} {pair:?} in the shader", atom.word);
        }
        // Every other line has to give a different answer somewhere, or the trial could not tell two pages apart.
        for (n, other) in ATOMS.iter().enumerate() { if n != at { assert!(given.chunks(2).any(|p| (atom.rust)(p[0], p[1]) != (other.rust)(p[0], p[1])), "{} and {} look the same", atom.word, other.word) } }
        println!("{:<12} {:<10} {} pairs agree in Rust, WebAssembly and WGSL", atom.word, atom.wasm, drawn.len());
    }
}

/// The answer of a program that somebody else wrote, folded in the same way.
fn known(block: &[u32]) -> u32 {
    let mut state = [0x6a09e667u32, 0xbb67ae85, 0x3c6ef372, 0xa54ff53a, 0x510e527f, 0x9b05688c, 0x1f83d9ab, 0x5be0cd19];
    let bytes: Vec<u8> = block.iter().flat_map(|w| w.to_be_bytes()).collect();
    sha2::compress256(&mut state, &[*sha2::digest::generic_array::GenericArray::from_slice(&bytes)]);
    state.iter().fold(0, |a, b| a ^ b)
}
fn hash(card: &Card) {
    let (text, used) = translate(GUEST, &ATOMS.iter().collect::<Vec<_>>()).unwrap();
    println!("one block of SHA-256 becomes {} steps: {used:?}", used.values().sum::<usize>());
    let mut seed = 0x35ac_b914_25f7_081d;
    let mut given: Vec<u32> = [0u32, u32::MAX, 1, 0x8000_0000].iter().flat_map(|w| [*w; 16]).collect();
    given.extend((0..16 * 65_532).map(|_| noise(&mut seed)));
    let engine = Engine::default();
    let mut store = Store::new(&engine, ());
    let guest = Instance::new(&mut store, &Module::new(&engine, GUEST).unwrap(), &[]).unwrap().get_func(&mut store, "block").unwrap();
    let drawn = card.run(&text, 16, &given);
    for (n, (block, drawn)) in given.chunks(16).zip(&drawn).enumerate() {
        let right = known(block);
        assert_eq!(right, *drawn, "block {n} on the graphics card");
        if n < 4096 { let mut out = [wasmtime::Val::I32(0)]; guest.call(&mut store, &block.iter().map(|w| wasmtime::Val::I32(*w as i32)).collect::<Vec<_>>(), &mut out).unwrap(); assert_eq!(right, out[0].unwrap_i32() as u32, "block {n} in WebAssembly") }
    }
    println!("{} blocks agree with an independent SHA-256", drawn.len());
}
/// The text of the page `hash` runs as it stands, because Rust and WGSL read these lines in the same way.
fn same_text(card: &Card) {
    let mut seed = 0x9e37_79b9_7f4a_7c15;
    let given: Vec<u32> = (0..300_000).map(|_| noise(&mut seed)).collect();
    let drawn = card.run(&format!("{HASH}\nfn ask(at: u32) -> u32 {{ let x = given[at]; let y = given[at + 1u]; let z = given[at + 2u]; return choice(x, y, z) + majority(x, y, z) * 3u + early(x) * 5u + late(x) * 7u + upper(x) * 9u + lower(x) * 11u; }}"), 3, &given);
    #[allow(unused_parens)]
    mod page { include!(concat!(env!("OUT_DIR"), "/hash.rs")); pub fn all(x: u32, y: u32, z: u32) -> u32 { [(choice(x, y, z), 1), (majority(x, y, z), 3), (early(x), 5), (late(x), 7), (upper(x), 9), (lower(x), 11)].iter().fold(0u32, |s, (v, f)| s.wrapping_add(v.wrapping_mul(*f))) } }
    for (g, d) in given.chunks(3).zip(&drawn) { assert_eq!(page::all(g[0], g[1], g[2]), *d) }
    println!("the seven functions of hash: the same text gives the same {} answers in Rust and WGSL", drawn.len());
}
/// Without the page of an atom that the hash uses, there is no hash.
fn missing() {
    let (_, used) = translate(GUEST, &ATOMS.iter().collect::<Vec<_>>()).unwrap();
    let words: BTreeSet<_> = ATOMS.iter().map(|a| a.word).collect();
    for word in words { let left: Vec<_> = ATOMS.iter().filter(|a| a.word != word).collect(); match translate(GUEST, &left) { Err(e) => println!("without {word}: {e}"), Ok(_) => assert!(!used.contains_key(word)) } }
}
fn main() { let card = Card::open(); atoms(&card); same_text(&card); hash(&card); missing() }
