use std::{collections::{BTreeMap, BTreeSet, HashSet}, env, fs, io::*, process::*};

enum Part { Word(String), Pair(Box<Part>, Box<Part>) }
use Part::*;

fn git(args: &[&str], input: &str) -> String {
    let mut child = Command::new("git").args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).env("GIT_AUTHOR_NAME", "build").env("GIT_AUTHOR_EMAIL", "build").env("GIT_AUTHOR_DATE", "@0 +0000").env("GIT_COMMITTER_NAME", "build").env("GIT_COMMITTER_EMAIL", "build").env("GIT_COMMITTER_DATE", "@0 +0000").spawn().expect("git");
    child.stdin.take().unwrap().write_all(input.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    if !output.status.success() { exit(1) }
    String::from_utf8(output.stdout).unwrap()
}
fn word(name: &str) -> Part { Word(name.into()) }
fn pair(first: Part, second: Part) -> Part { Pair(Box::new(first), Box::new(second)) }
fn join(sign: &str, one: Part, other: Part) -> Part { pair(pair(word(sign), one), other) }

fn signs(line: &str) -> Vec<String> {
    let mut found: Vec<String> = vec![];
    let mut open = false;
    for sign in line.chars() {
        let letter = sign.is_alphanumeric() || sign == '_';
        if letter && open { found.last_mut().unwrap().push(sign) } else if !sign.is_whitespace() { found.push(sign.into()) }
        open = letter;
    }
    found.reverse();
    found
}
fn either(rest: &mut Vec<String>) -> Part {
    let mut left = both(rest);
    while rest.last().map_or(false, |s| s == "|") {
        rest.pop();
        if rest.last().map_or(false, |s| s == "|") { rest.pop(); }
        left = join("or", left, both(rest));
    }
    left
}
fn both(rest: &mut Vec<String>) -> Part {
    let mut left = one(rest);
    while rest.last().map_or(false, |s| s == "&") {
        rest.pop();
        if rest.last().map_or(false, |s| s == "&") { rest.pop(); }
        left = join("and", left, one(rest));
    }
    left
}
fn one(rest: &mut Vec<String>) -> Part {
    match rest.pop().as_deref() {
        Some("!") => pair(word("not"), one(rest)),
        Some("(") => { let inner = either(rest); assert_eq!(rest.pop().as_deref(), Some(")")); inner }
        Some(name) => word(name),
        None => panic!("a statement stops too early"),
    }
}
fn read(line: &str) -> Part { let mut rest = signs(line); let part = either(&mut rest); assert!(rest.is_empty(), "{}", line); part }

fn write(part: &Part) -> String {
    let closed = |p: &Part| match p { Pair(a, _) if matches!(&**a, Pair(..)) => format!("({})", write(p)), _ => write(p) };
    let chain = |p: &Part, sign: &str| match p { Pair(a, _) if matches!(&**a, Pair(s, _) if matches!(&**s, Word(w) if w == sign)) => write(p), _ => closed(p) };
    match part {
        Word(name) => name.clone(),
        Pair(first, second) => match &**first {
            Word(_) => format!("!{}", closed(second)),
            Pair(sign, left) => { let name = write(sign); format!("{} {} {}", chain(left, &name), if name == "and" { "&" } else { "|" }, closed(second)) }
        },
    }
}
fn uses(part: &Part) -> BTreeSet<String> {
    match part {
        Word(name) => [name.clone()].into(),
        Pair(a, b) => uses(a).into_iter().chain(uses(b)).filter(|w| !["and", "or", "not", "true", "false"].contains(&w.as_str())).collect(),
    }
}

struct Store { built: HashSet<String>, new: Vec<String>, trees: usize }
impl Store {
    fn keep(&mut self, part: &Part) -> (String, bool) {
        let Pair(first, second) = part else { let Word(name) = part else { unreachable!() }; return (git(&["hash-object", "-w", "--stdin"], name).trim().into(), false) };
        let parts = [self.keep(first), self.keep(second)];
        let lines: String = parts.iter().enumerate().map(|(i, (hash, tree))| format!("{} {hash}\t{i}\n", if *tree { "040000 tree" } else { "100644 blob" })).collect();
        let hash: String = git(&["mktree"], &lines).trim().into();
        self.trees += 1;
        if self.built.insert(hash.clone()) {
            let mut args = vec!["commit-tree".to_string(), hash.clone()];
            for (below, tree) in &parts { if *tree { args.extend(["-p".into(), format!("refs/tree/{below}")]); } }
            let commit = git(&args.iter().map(|s| s.as_str()).collect::<Vec<_>>(), &write(part));
            git(&["update-ref", &format!("refs/tree/{hash}"), commit.trim()], "");
            self.new.push(write(part));
        }
        (hash, true)
    }
}
fn whole(mut rules: Vec<(String, Part)>, bit: usize) -> Option<Part> {
    if rules.len() < 2 { return rules.pop().map(|r| r.1) }
    let place = |hash: &str| u8::from_str_radix(&hash[bit / 4..bit / 4 + 1], 16).unwrap() >> (3 - bit % 4) & 1 == 1;
    let (one, other): (Vec<_>, Vec<_>) = rules.into_iter().partition(|r| place(&r.0));
    match (whole(one, bit + 1), whole(other, bit + 1)) { (Some(a), Some(b)) => Some(join("and", a, b)), (a, b) => a.or(b) }
}
fn lines(part: &Part) -> Vec<String> {
    if let Pair(a, right) = part {
        if let Pair(sign, left) = &**a {
            if write(sign) == "and" { return [lines(left), lines(right)].concat() }
        }
    }
    vec![write(part)]
}

/// The text is the page as a reader sees it. The rows hold the same statements for this program: the definition with its keywords on the second line, and then each role with its lines.
/// So the form of a page can change without a change here.
struct Page { folder: String, name: String, meaning: String, text: String, rows: String, pairs: Vec<(String, String)>, code: Option<String> }
/// A statement without the prose before the word that plays the role. A rule and its label begin there.
fn bare(line: &str, all: &page::Library) -> String { page::entity(line, all).map_or(line, |e| &line[e.0..]).into() }
fn rows(folder: &str, word: &page::Word, all: &page::Library) -> String {
    let mut out = format!("[{folder}](/{folder})\n{}\n", page::define(&bare(&word.meaning.join(" "), all), all));
    for (role, lines) in &word.blocks { out += &format!("\n[{role}](/{role})\n{}\n", lines.iter().map(|l| bare(l, all)).collect::<Vec<_>>().join("\n")) }
    out
}

fn block(text: &str, marker: &str) -> Option<String> {
    let after = text.split_once(marker)?.1;
    Some(after.split_once("\n```")?.0.trim().into())
}
/// A text without its links.
fn unlinked(text: &str) -> String {
    let (mut out, mut rest) = (String::new(), text);
    while let Some((before, after)) = rest.split_once('[') {
        let Some((name, after)) = after.split_once("](").and_then(|(n, a)| Some((n, a.split_once(')')?.1))) else { break };
        out += before; out += name; rest = after;
    }
    out + rest
}
fn code(text: &str) -> Option<String> {
    ["\n[code](/code)\n```rust\n", "\n[Code](/code)\n```rust\n", "\n\n```rust\n"].iter().find_map(|m| block(text, m)).or_else(|| {
        let rust = block(text, "\n[Rust](/language)\n```rust\n")?;
        let wgsl = block(text, "\n[WGSL](/language)\n```wgsl\n");
        if wgsl.as_deref() == Some(rust.as_str()) || wgsl.is_none() { Some(rust) } else { None }
    })
}
fn plain(line: &str) -> bool {
    !line.contains('\n') && line.chars().all(|c| c.is_alphanumeric() || "_!&|() ".contains(c))
}
fn marked(line: &str) -> String {
    let mut out = String::new();
    let mut name = String::new();
    for c in line.chars().chain([' ']) {
        if c.is_alphanumeric() || c == '_' { name.push(c); continue }
        if !name.is_empty() && name != "true" && name != "false" { name.push('_') }
        out += &name; name.clear(); out.push(c);
    }
    out.pop(); out
}
fn part(line: &str) -> bool { line.starts_with("fn ") || line.starts_with("struct ") }
fn small(line: &str) -> bool { line.starts_with("fn ") && !["str", "String", "World", "Option", "Value", ": &"].iter().any(|k| line.contains(k)) }
fn numeric(src: &str) -> bool {
    src.chars().all(|c| c.is_alphanumeric() || "_!&|()<>=+-*/%.,; \n\t".contains(c))
        && (src.contains('<') || src.contains('>') || src.contains("==") || src.contains("!="))
}

fn tokens(src: &str) -> Vec<String> {
    let mut out = vec![];
    let chars: Vec<char> = src.chars().collect();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_whitespace() { i += 1; continue; }
        if c.is_ascii_alphabetic() || c == '_' {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_alphanumeric() || chars[i] == '_') { i += 1; }
            out.push(chars[start..i].iter().collect());
            continue;
        }
        if c.is_ascii_digit() {
            let start = i;
            while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') { i += 1; }
            out.push(chars[start..i].iter().collect());
            continue;
        }
        if i + 1 < chars.len() {
            let pair: String = [c, chars[i + 1]].iter().collect();
            if ["<=", ">=", "==", "!=", "&&", "||"].contains(&pair.as_str()) {
                out.push(pair);
                i += 2;
                continue;
            }
        }
        out.push(c.to_string());
        i += 1;
    }
    out
}

fn builtins() -> [&'static str; 10] {
    ["let", "true", "false", "min", "max", "select", "abs", "clamp", "floor", "f32"]
}

fn leaf_fields(src: &str, locals: &mut BTreeSet<String>, fields: &mut BTreeSet<String>) {
    let toks = tokens(src);
    let mut i = 0;
    while i < toks.len() {
        if toks[i] == "let" && i + 1 < toks.len() {
            locals.insert(toks[i + 1].clone());
            i += 2;
            continue;
        }
        let t = &toks[i];
        if t.chars().next().is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
            && !builtins().contains(&t.as_str())
            && !locals.contains(t)
        {
            fields.insert(t.clone());
        }
        i += 1;
    }
}

fn rewrite_leaf(src: &str, fields: &BTreeSet<String>, wgsl: bool) -> String {
    let mut out = String::new();
    let mut locals = BTreeSet::new();
    let stmts: Vec<&str> = src.lines().map(|l| l.trim()).filter(|l| !l.is_empty()).collect();
    for (idx, stmt) in stmts.iter().enumerate() {
        let last = idx + 1 == stmts.len();
        let toks = tokens(stmt);
        let mut rendered = String::new();
        let mut i = 0;
        while i < toks.len() {
            let t = &toks[i];
            if t == "let" && i + 1 < toks.len() {
                locals.insert(toks[i + 1].clone());
                rendered.push_str("let ");
                rendered.push_str(&toks[i + 1]);
                i += 2;
                continue;
            }
            if fields.contains(t) && !locals.contains(t) {
                rendered.push_str("w.");
                rendered.push_str(t);
            } else if t == "&&" && wgsl {
                rendered.push_str(" && ");
            } else if t == "||" && wgsl {
                rendered.push_str(" || ");
            } else if ["+", "-", "*", "/", "%", "<", "<=", ">", ">=", "==", "!=", "=", "&", "|", "&&", "||"].contains(&t.as_str()) {
                rendered.push(' ');
                rendered.push_str(t);
                rendered.push(' ');
            } else if t.chars().all(|c| c.is_ascii_digit()) {
                rendered += &format!("{t}.0");
            } else if t == "," {
                rendered.push_str(", ");
            } else {
                rendered.push_str(t);
            }
            i += 1;
        }
        if last && !rendered.ends_with(';') {
            out += &format!("  return {rendered};\n");
        } else {
            out += &format!("  {rendered}\n");
        }
    }
    out
}

fn quoted(text: &str) -> String { format!("\"{}\"", text.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")) }
fn stored(place: &str, kind: &str, text: &str) -> String {
    let mut child = Command::new("openssl").args(["dgst", "-sha256", "-r"]).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().expect("openssl");
    child.stdin.take().unwrap().write_all(text.as_bytes()).unwrap();
    let output = child.wait_with_output().unwrap();
    let digest = String::from_utf8(output.stdout).unwrap()[..64].to_string();
    fs::write(format!("{place}/blobs/sha256/{digest}"), text).unwrap();
    format!("\"mediaType\":\"{kind}\",\"digest\":\"sha256:{digest}\",\"size\":{}", text.len())
}
/// Each statement is an annotation too, with its role as the key. A role that an older page still uses twice holds both lines.
fn artifact(place: &str, tag: &str, meaning: &str, pairs: &[(String, String)], files: Vec<(&str, String)>) -> String {
    let layers: Vec<String> = files.iter().map(|(name, text)| {
        let kind = if name.ends_with(".rs") { "text/x-rust" } else if name.ends_with(".wgsl") { "text/wgsl" } else { "text/markdown" };
        format!("{{{},\"annotations\":{{\"org.opencontainers.image.title\":{}}}}}", stored(place, kind, text), quoted(name))
    }).collect();
    let empty = stored(place, "application/vnd.oci.empty.v1+json", "{}");
    let mut notes: BTreeMap<&str, String> = BTreeMap::new();
    if !meaning.is_empty() { notes.insert("org.opencontainers.image.description", meaning.into()); }
    for (role, text) in pairs { notes.entry(role).and_modify(|t| { t.push('\n'); t.push_str(text) }).or_insert(text.clone()); }
    let about = if notes.is_empty() { String::new() } else { format!(",\"annotations\":{{{}}}", notes.iter().map(|(key, text)| format!("{}:{}", quoted(key), quoted(text))).collect::<Vec<_>>().join(",")) };
    let manifest = format!("{{\"schemaVersion\":2,\"mediaType\":\"application/vnd.oci.image.manifest.v1+json\",\"artifactType\":\"text/markdown\",\"config\":{{{empty}}},\"layers\":[{}]{about}}}", layers.join(","));
    format!("{{{},\"annotations\":{{\"org.opencontainers.image.ref.name\":{}}}}}", stored(place, "application/vnd.oci.image.manifest.v1+json", &manifest), quoted(tag))
}

/// A definition that its keywords turned into a function: the names of its numbers and its text for the graphics processor.
struct Said { numbers: Vec<String>, shader: String }

/// A page whose code is nothing but arms of a macro makes its word a keyword. One macro gets the arms of all keywords and reads every definition
/// that links to one. It takes the keywords in their order and ignores each word without a link, so the definition itself becomes a function.
fn keywords(pages: &[Page]) -> (String, BTreeMap<String, Said>) {
    let arms: Vec<(&str, Vec<(&str, &str)>)> = pages.iter().filter_map(|p| Some((p.name.as_str(), p.code.as_ref()?.lines().map(|l| l.split_once(" => ").filter(|l| l.0.starts_with(['$', '[']))).collect::<Option<Vec<_>>>()?))).collect();
    let said: Vec<(&str, &str)> = pages.iter().filter_map(|p| Some((p.name.as_str(), p.rows.lines().nth(1)?.trim()))).filter(|(_, line)| line.starts_with('[') && arms.iter().any(|a| line.contains(&format!("[{0}](/{0})", a.0)) || line.split(' ').any(|w| w == a.0))).collect();
    if said.is_empty() { return Default::default() }
    let mut out = String::from("/// The state is { name [numbers] (sign) (body) }, and each word hands it on to the next one.\nmacro_rules! read {\n    ({ $n:ident [$($p:ident)*] ($($s:tt)*) ($($b:tt)+) }) => { #[allow(dead_code)] pub mod $n {\n        pub fn holds($($p: f32),*) -> bool { $($s)* ($($b)+) }\n        pub const NUMBERS: &[&str] = &[$(stringify!($p)),*];\n        pub const SHADER: &str = concat!(\"fn \", stringify!($n), \"_holds(\", $(stringify!($p), \": f32, \",)* \") -> bool { return \", stringify!($($s)* ($($b)+)), \"; }\");\n    } };\n    ({ $n:ident $p:tt $s:tt () }) => { #[allow(dead_code)] pub mod $n { pub const NUMBERS: &[&str] = &[]; pub const SHADER: &str = \"\"; } };\n");
    for (word, lines) in &arms {
        for (from, to) in lines { out += &format!("    ({{ $n:ident {from} }} [{word}] $l:tt $($r:tt)*) => {{ read!{{ {{ $n {to} }} $($r)* }} }};\n") }
        out += &format!("    ($s:tt [{word}] $l:tt $($r:tt)*) => {{ compile_error!(\"this keyword does not fit here: {word}\"); }};\n    ($s:tt {word} $($r:tt)*) => {{ compile_error!(\"this keyword needs its link: {word}\"); }};\n");
    }
    out += "    ($s:tt [$w:ident] $l:tt $($r:tt)*) => { compile_error!(concat!(\"this link has no macro: \", stringify!($w))); };\n    ($s:tt $w:tt $($r:tt)*) => { read!{ $s $($r)* } };\n}\n";
    // The first word says what kind of thing it is, and only the words after it change the code.
    for (name, line) in &said { let rest = line.split_once(')').map_or("", |l| l.1).replace(['`', '\''], " "); out += &format!("read!{{ {{ {name} [] () () }}{rest} }}\n") }
    // Only Rust itself runs a macro, so a small program asks it for what the graphics processor needs.
    let place = env::temp_dir().join(format!("build-{}", id()));
    fs::create_dir_all(&place).unwrap();
    let ask = said.iter().map(|(name, _)| format!("println!(\"{name}\\t{{}}\\t{{}}\", {name}::NUMBERS.join(\" \"), {name}::SHADER);")).collect::<String>();
    fs::write(place.join("said.rs"), format!("{out}fn main() {{ {ask} }}\n")).unwrap();
    let done = Command::new("rustc").args(["--edition", "2021", "-A", "warnings", "-o"]).arg(place.join("said")).arg(place.join("said.rs")).status().expect("rustc").success();
    let answer = if done { Command::new(place.join("said")).output().unwrap().stdout } else { vec![] };
    fs::remove_dir_all(&place).ok();
    if !done { exit(1) }
    let found = String::from_utf8(answer).unwrap().lines().filter_map(|l| { let mut l = l.split('\t'); let (name, numbers, shader) = (l.next()?, l.next()?, l.next()?); (!shader.is_empty()).then(|| (name.into(), Said { numbers: numbers.split(' ').map(String::from).collect(), shader: shader.into() })) }).collect();
    (out, found)
}
#[allow(dead_code)]
#[path = "../page/main.rs"]
mod page;

/// The pages of a commit, each made of its files.
fn library<'a>(paths: impl Iterator<Item=&'a str> + Clone, mut get: impl FnMut(&str) -> String) -> (page::Library, BTreeMap<&'a str, page::Word>) {
    let mut words: BTreeMap<&str, page::Word> = BTreeMap::new();
    let mut all = page::Library::default();
    for path in paths.clone() { if let Some((folder, "AGENTS.md")) = path.split_once('/') { all.words.insert(folder.into()); } }
    for (folder, path) in page::sentences(paths.clone()) { page::place(words.entry(folder).or_default(), path, get(&format!("{folder}/{path}")).trim_end().into()) }
    for (folder, word) in &words {
        all.words.insert(folder.to_string());
        if let Some(thing) = &word.thing { all.outside.insert(folder.to_string(), thing.clone()); }
        if page::keyword(&word.code) { all.keywords.insert(folder.to_string()); }
        for role in word.blocks.keys() { all.add(folder, role) }
    }
    all.tongues = page::sentences(paths.clone()).into_iter().filter(|p| p.1 == page::TONGUE).map(|p| p.0.into()).collect();
    for (folder, path) in page::sentences(paths.clone()) { if path.split_once('/').is_some_and(|p| p.0 == page::OLD) { all.old.insert(folder.into(), get(&format!("{folder}/{path}")).trim_end().into()); } }
    all.expect(&paths.collect::<Vec<_>>());
    (all, words)
}

/// A predicate can require a yes from all or any of the predicates it names.
/// Read the same sentence on a numbered page and on its published copy.
fn requirements(text: &str) -> Option<Part> {
    let mut rule = None;
    for section in text.split("\n\n") {
        let Some((heading, body)) = section.split_once('\n') else { continue };
        let sign = match heading.trim() {
            "[and](/and)" => "and",
            "[or](/or)" => "or",
            _ => continue,
        };
        for line in body.lines() {
            let sentence = unlinked(line.trim());
            let Some((_, list)) = sentence.split_once("needs a yes from ") else { continue };
            let words: Vec<_> = list.split(&format!(" {sign} ")).collect();
            assert!(words.len() > 1 && words.iter().all(|w| !w.is_empty() && w.bytes().all(|c| c.is_ascii_lowercase())), "invalid predicate list: {list}");
            let parts = words.into_iter().map(word).reduce(|a,b| join(sign,a,b)).unwrap();
            assert!(rule.replace(parts).is_none(), "two lists of predicates on one page");
        }
    }
    rule
}
fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let mut rules = BTreeMap::new();
    let mut leaves = BTreeMap::new();
    let mut pages = vec![];
    let paths = git(&["ls-tree", "-r", "--full-tree", "--name-only", &args[0]], "");
    // Resolve all candidate blobs at the same revision in one Git request.
    let entries: Vec<_> = paths.lines().filter(|path| {
        path.ends_with("/AGENTS.md") || path.matches('/').count() <= 2 && !path.rsplit('/').next().unwrap().contains('.')
    }).collect();
    let objects: Vec<_> = entries.iter().map(|p| format!("{}:{p}", args[0])).collect();
    let files: BTreeMap<_,_> = entries.iter().copied().zip(page::contents(&objects)).collect();
    let (library, mut words) = library(entries.iter().copied(), |path| files[path].clone());
    page::tell(&args[0], words.values_mut(), &library);
    for (folder, word) in &words {
        let errors = page::wrong(folder, word, &library);
        assert!(errors.is_empty(), "{}", errors.join("\n"));
        pages.push(Page {
            folder: folder.to_string(),
            name: folder.replace('-', "_"),
            meaning: bare(&word.meaning.join(" "), &library),
            text: page::write(folder, word, &library),
            rows: rows(folder, word, &library),
            pairs: page::pairs(word).into_iter().map(|(role, text)| { let line = page::heard(&page::line(&role, &text, &library)); (role, line) }).chain(word.thing.iter().map(|t| (page::SOURCE.to_string(), t.clone()))).collect(),
            code: (!word.code.is_empty()).then(|| word.code.clone()),
        });
    }
    for path in paths.lines() {
        let Some(folder) = path.strip_suffix("/AGENTS.md") else { continue };
        if words.contains_key(folder) { continue }
        let text = files[path].replace('\u{a0}', "").replace("  \n", "\n");
        let own = |name: &str| name.to_lowercase().replace(' ', "-") == folder.rsplit('/').next().unwrap();
        let short = text.lines().next().and_then(|l| l.strip_prefix('[')?.split_once("](")).and_then(|(name, rest)| Some((name, rest.split_once("): ")?.1))).filter(|l| own(l.0)).map(|l| unlinked(l.1));
        let Some(meaning) = short.or_else(|| text.split("\n\n").find_map(|b| b.split_once('\n').filter(|b| b.0.starts_with('[') && (b.0.ends_with(&format!("](/{folder})")) || b.0.strip_suffix("](/term)").is_some_and(|n| n[1..].replace(' ', "-") == folder.rsplit('/').next().unwrap()) || b.0.ends_with(')') && b.0[1..].split_once("](https://").is_some_and(|l| l.0.to_lowercase().replace(' ', "-") == folder.rsplit('/').next().unwrap()))).map(|b| unlinked(b.1.trim())))) else { continue };
        let name = folder.rsplit('/').next().unwrap().replace('-', "_");
        let block = code(&text);
        pages.push(Page { folder: folder.into(), name, meaning, rows: text.clone(), text, pairs: vec![], code: block });
    }
    let mut joined = BTreeSet::new();
    for p in &pages {
        if let Some(part) = requirements(&p.rows) {
            assert!(p.code.is_none(), "{} also has code", p.name);
            joined.insert(p.name.clone());
            rules.insert(p.name.clone(), part);
        }
        let Some(src) = p.code.as_deref() else { continue };
        if plain(src) { rules.insert(p.name.clone(), read(src)); }
        else if numeric(src) { leaves.insert(p.name.clone(), src.to_string()); }
    }
    let (macros, said) = keywords(&pages);
    // One rule is said once. The sentence counts, because a human and the program read the same words there.
    for name in said.keys() { if leaves.remove(name).is_some() { eprintln!("{name} says its rule twice, so only its definition counts") } }
    let mut fields: BTreeSet<String> = said.iter().flat_map(|(name, s)| s.numbers.iter().map(move |n| format!("{name}_{n}"))).collect();
    for src in leaves.values() {
        let mut locals = BTreeSet::new();
        leaf_fields(src, &mut locals, &mut fields);
    }
    let mut open: BTreeSet<String> = rules.iter().filter(|(_, p)| !uses(p).is_empty()).flat_map(|(w, p)| uses(p).into_iter().chain([w.clone()])).chain(leaves.keys().chain(said.keys()).cloned()).collect();
    let mut order: Vec<String> = vec![];
    while !open.is_empty() {
        let mut next: Vec<String> = open.iter().filter(|w| rules.get(*w).map_or(true, |p| uses(p).iter().all(|u| u == *w || order.contains(u)))).cloned().collect();
        if next.is_empty() { next = open.iter().cloned().collect(); eprintln!("these words need each other: {}", next.join(", ")); }
        for w in next { open.remove(&w); order.push(w); }
    }
    // A misspelling must not turn a dependency into a new input bit.
    let mut available: BTreeSet<_> = leaves.keys().chain(said.keys()).cloned().collect();
    for name in &order {
        if joined.contains(name) {
            for part in uses(&rules[name]) {
                assert!(available.contains(&part), "{name} needs an earlier predicate named {part}");
            }
            available.insert(name.clone());
        }
    }
    let words = order.len().div_ceil(32).max(1);
    let all = rules.iter().map(|(w, p)| (git(&["hash-object", "--stdin"], w), if uses(p).is_empty() { read(&write(p)) } else { join("or", pair(word("not"), word(w)), read(&write(p))) })).collect();
    let all = whole(all, 0).expect("no statement");
    let mut store = Store { built: git(&["for-each-ref", "--format=%(refname:lstrip=2)", "refs/tree"], "").lines().map(String::from).collect(), new: vec![], trees: 0 };
    let (root, _) = store.keep(&all);
    if env::var("BUILD_NO_REF").is_err() {
        git(&["update-ref", "refs/heads/build", &format!("refs/tree/{root}")], "");
    }
    eprintln!("{} trees, {} of them new, {} words in {} u32 slots, {} leaf predicates, {} world fields", store.trees, store.new.len(), order.len(), words, leaves.len() + said.len(), fields.len());

    let mut rust = format!("#[allow(dead_code)] const WORDS: usize = {words};\n#[allow(dead_code)] const NAMES: [&str; {}] = [{}];\n", order.len(), order.iter().map(|w| format!("\"{w}\"")).collect::<Vec<_>>().join(", "));
    // The label of a rule is its own sentence, so a no can say what should have been true: the definition, or else the line that repeats the code.
    // Only if the page says nothing about the rule, the first line of the commit that last changed the code has to do.
    let label = |word: &String| {
        if let Some(p) = pages.iter().find(|p| p.name == *word && (said.contains_key(word) || joined.contains(word))) { return p.meaning.clone() }
        let Some((page, code)) = pages.iter().find(|p| p.name == *word).and_then(|p| Some((p, p.code.as_ref()?))) else { return String::new() };
        if page.meaning.starts_with("Predicate ") && !page.rows.contains(&format!("`{code}`")) { return page.meaning.clone() }
        page.rows.lines().find(|l| l.contains(&format!("`{code}`"))).map(|l| unlinked(l.trim())).unwrap_or_else(|| git(&["log", "-1", "--full-history", "--diff-filter=AM", "--format=%s", &args[0], "--", &format!("{}/code", page.folder)], "").trim().to_string())
    };
    rust += &format!("#[allow(dead_code)] const LABELS: [&str; {}] = [{}];\n", order.len(), order.iter().map(|w| quoted(&label(w))).collect::<Vec<_>>().join(", "));
    let mut wgsl = format!("const WORDS: u32 = {words}u;\n");
    if !fields.is_empty() {
        rust += "#[allow(dead_code)] fn select(no: f32, yes: f32, when: bool) -> f32 { if when { yes } else { no } }\n#[allow(dead_code)] fn min(a: f32, b: f32) -> f32 { a.min(b) }\n#[allow(dead_code)] fn max(a: f32, b: f32) -> f32 { a.max(b) }\n";
        rust += "#[allow(dead_code)] #[repr(C)]\n#[derive(Clone, Copy, Debug, Default)]\nstruct World {\n";
        wgsl += "struct World {\n";
        for f in &fields {
            rust += &format!("  {f}: f32,\n");
            wgsl += &format!("  {f}: f32,\n");
        }
        rust += "}\n";
        rust += &format!("#[allow(dead_code)] impl World {{ fn words(&self) -> [u32; {}] {{ [{}] }} }}\n", fields.len(),
            fields.iter().map(|f| format!("self.{f}.to_bits()")).collect::<Vec<_>>().join(", "));
        wgsl += "}\n";
    }
    for (name, src) in &leaves {
        rust += &format!("#[allow(dead_code)] fn leaf_{name}(w: &World) -> bool {{\n{}}}\n", rewrite_leaf(src, &fields, false));
        wgsl += &format!("fn leaf_{name}(w: World) -> bool {{\n{}}}\n", rewrite_leaf(src, &fields, true));
    }
    for (name, s) in &said {
        let numbers = s.numbers.iter().map(|n| format!("w.{name}_{n}")).collect::<Vec<_>>().join(", ");
        rust += &format!("#[allow(dead_code)] fn leaf_{name}(w: &World) -> bool {{ {name}::holds({numbers}) }}\n");
        wgsl += &format!("{}\nfn leaf_{name}(w: World) -> bool {{ return {name}_holds({numbers}); }}\n", s.shader);
    }
    for line in pages.iter().filter_map(|p| p.code.as_ref()).flat_map(|c| c.lines()).filter(|l| small(l)) { rust += &format!("{line}\n"); wgsl += &format!("{line}\n"); }
    let program: String = pages.iter().filter_map(|p| p.code.as_ref()).flat_map(|c| c.lines()).filter(|l| part(l) && !small(l)).map(|l| format!("{l}\n")).collect();
    rust += "#[allow(dead_code)] fn graph(bits: &[u32; WORDS]) -> bool {\n";
    wgsl += "fn graph(bits: array<u32, WORDS>) -> bool {\n";
    for (i, w) in order.iter().map(|w| marked(w)).enumerate() {
        let slot = i / 32;
        let bit = i % 32;
        rust += &format!("  let {w} = ((bits[{slot}] >> {bit}) & 1) == 1;\n");
        wgsl += &format!("  let {w} = ((bits[{slot}u] >> {bit}u) & 1u) == 1u;\n");
    }
    let body = lines(&all).iter().map(|l| marked(l)).map(|l| if l.contains(' ') { format!("({l})") } else { l }).collect::<Vec<_>>().join(" &\n    ");
    rust += &format!("  return {body};\n}}\n");
    wgsl += &format!("  return {body};\n}}\n");

    let leaf = |w: &String| leaves.contains_key(w) || said.contains_key(w);
    if !leaves.is_empty() || !said.is_empty() {
        let mut derived = BTreeSet::new();
        for w in &order {
            if leaf(w) {
                derived.insert(w.clone());
            } else if let Some(p) = rules.get(w) {
                let u = uses(p);
                if !u.is_empty() && u.iter().all(|x| derived.contains(x)) { derived.insert(w.clone()); }
            }
        }
        let mut claim_list: Vec<String> = order.iter().filter(|w| derived.contains(*w)).cloned().collect();
        claim_list.sort();
        rust += "#[allow(dead_code)] fn evaluate(w: &World) -> [u32; WORDS] {\n  let mut bits = [0u32; WORDS];\n";
        wgsl += "fn evaluate(w: World) -> array<u32, WORDS> {\n  var bits: array<u32, WORDS>;\n";
        for (i, w) in order.iter().enumerate() {
            if !derived.contains(w) { continue; }
            let slot = i / 32;
            let bit = i % 32;
            if leaf(w) {
                rust += &format!("  let {w}_ = leaf_{w}(w);\n  if {w}_ {{ bits[{slot}] |= 1u32 << {bit}; }}\n");
                wgsl += &format!("  let {w}_ = leaf_{w}(w);\n  if {w}_ {{ bits[{slot}u] |= 1u << {bit}u; }}\n");
            } else if let Some(p) = rules.get(w) {
                let expr = marked(&write(p));
                rust += &format!("  let {w}_ = {expr};\n  if {w}_ {{ bits[{slot}] |= 1u32 << {bit}; }}\n");
                wgsl += &format!("  let {w}_ = {expr};\n  if {w}_ {{ bits[{slot}u] |= 1u << {bit}u; }}\n");
            }
        }
        rust += "  bits\n}\n";
        wgsl += "  return bits;\n}\n";
        rust += &format!("#[allow(dead_code)] const CLAIMS: [&str; {}] = [{}];\n#[allow(dead_code)] fn claims_holds(claim: u32, w: &World) -> bool {{\n  let bits = evaluate(w);\n  match claim {{\n", claim_list.len(), claim_list.iter().map(|c| format!("\"{c}\"")).collect::<Vec<_>>().join(", "));
        wgsl += &format!("const MANY: u32 = {}u;\nfn claims_holds(claim: u32, w: ptr<function, World>) -> bool {{\n  let bits = evaluate(*w);\n  switch claim {{\n", claim_list.len());
        for (idx, c) in claim_list.iter().enumerate() {
            let pos = order.iter().position(|w| w == c).unwrap();
            let slot = pos / 32;
            let bit = pos % 32;
            rust += &format!("    {idx} => ((bits[{slot}] >> {bit}) & 1) == 1,\n");
            wgsl += &format!("    case {idx}u: {{ return ((bits[{slot}u] >> {bit}u) & 1u) == 1u; }}\n");
        }
        rust += "    _ => false,\n  }\n}\n";
        wgsl += "    default: { return false; }\n  }\n}\n";
    }

    rust += &macros;

    let Some(place) = args.get(1) else { print!("{rust}"); return };
    pages.sort_by_key(|p| (order.iter().position(|w| *w == p.name).unwrap_or(order.len()), p.name.clone()));
    let index: String = pages.iter().map(|p| format!("[{}](/{})\n{}\n", p.name.replace('_', "-"), p.folder, p.meaning)).collect::<Vec<_>>().join("\n");
    fs::create_dir_all(format!("{place}/blobs/sha256")).unwrap();
    fs::write(format!("{place}/oci-layout"), "{\"imageLayoutVersion\":\"1.0.0\"}").unwrap();
    let mut all_manifests = vec![];
    let mut whole_files = vec![("AGENTS.md", index.clone()), ("README.md", index), ("graph.rs", rust), ("graph.wgsl", wgsl)];
    if !program.is_empty() { whole_files.push(("program.rs", program)); }
    for name in ["main.rs", "main.wgsl"] {
        let path = format!("processor/{name}");
        if git(&["ls-tree", "--name-only", &args[0], &path], "") != "" {
            whole_files.push((name, git(&["show", &format!("{}:{path}", args[0])], "")));
        }
    }
    all_manifests.push(artifact(place, "latest", "", &[], whole_files));
    for p in pages {
        let mut files = vec![("AGENTS.md", p.text.clone()), ("README.md", p.text)];
        let (rs, wg) = (format!("{}.rs", p.name), format!("{}.wgsl", p.name));
        if let Some(src) = p.code {
            files.push((&rs, src.clone() + "\n"));
            if src.lines().all(|l| !part(l) || small(l)) { files.push((&wg, src + "\n")); }
        }
        all_manifests.push(artifact(place, &p.folder.replace('/', "."), &p.meaning, &p.pairs, files));
    }
    fs::write(format!("{place}/index.json"), format!("{{\"schemaVersion\":2,\"mediaType\":\"application/vnd.oci.image.index.v1+json\",\"manifests\":[{}]}}", all_manifests.join(","))).unwrap();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sentences_of_both_forms_make_a_page() {
        let files = BTreeMap::from([
            ("exam/type/trial", "An exam is a type of trial that somebody writes\n"),
            ("exam/step/order", "The first step follows an order"),
            ("exam/code/0", "x > y"),
            ("exam/code/rule", "The code of an exam follows no rule"),
            ("exam/main.rs", "ignored"),
            ("type/1", "Rule that sorts"),
            ("code/1", "Rule for a computer"),
            ("trial/1", "Step that tests a rule\n"),
            ("step/1", "Act in a row"),
            ("rule/1", "Step that somebody follows"),
            ("order/1", "Rule that puts one thing before another"),
            ("trial/order/10", "Step at the end"),
            ("trial/order/2", "Step after the first"),
            ("trial/order/1", "Step at the start"),
            ("trial/code/0", "x > y\n"),
            ("trial/main.rs", "ignored"),
            ("archive/cache/1", "ignored"),
        ]);
        let (all, words) = library(files.keys().copied(), |p| files[p].into());
        assert_eq!(words.len(), 7);
        assert_eq!(page::write("exam", &words["exam"], &all), "An exam is a type of [trial](/trial) that somebody writes.  \nThe [code](/code) of an exam follows no [rule](/rule).  \nThe first [step](/step) follows an [order](/order).\n\n[code](/code)  \n```rust\nx > y\n```\n");
        assert_eq!(page::atoms("exam", &words["exam"], &all)[0], ("exam/type/trial".into(), "An exam is a type of trial that somebody writes".into()));
        let word = &words["trial"];
        assert_eq!(word.code, "x > y");
        assert_eq!(word.blocks["order"], ["Step at the start", "Step after the first", "Step at the end"]);
        let rendered = page::write("trial", word, &all);
        assert!(rendered.starts_with("[Step](/step) that tests a rule.  \n[order](/order): [Step](/step) at the start.  \n"));
        assert!(rendered.contains("[code](/code)"));
        assert!(page::wrong("trial", word, &all).is_empty());
    }

    #[test]
    fn a_word_without_a_page_gets_no_link() {
        let files = BTreeMap::from([
            ("exam/type/trial", "An exam is a type of trial that somebody writes"),
            ("exam/step/order", "The first step follows an order"),
            ("exam/sign/rule", "It follows a rule"),
            ("step/AGENTS.md", "older"),
            ("term/1", "Step in a row"),
            ("word/1", "Step in a row"),
            ("deprecation/type/rule", "A deprecation is a rule about words"),
            ("trial/deprecation/rule", "A rule needs a more exact word"),
            ("exam/term/word", "The term comes from a word for weighing"),
            ("trial/type/step", "A trial is a step that tests a rule"),
            ("site/0", "Some Site https://example.org/"),
            ("site/type/trial", "Some Site is a trial that anybody can visit"),
        ]);
        let (all, words) = library(files.keys().copied(), |p| files[p].into());
        assert!(page::wrong("exam", &words["exam"], &all).is_empty());
        let rendered = page::write("exam", &words["exam"], &all);
        assert!(rendered.contains("The first [step](/step) follows an order."), "{rendered}");
        assert!(rendered.contains("sign: It follows a rule."), "{rendered}");
        assert!(rendered.contains("An exam is a type of [trial](/trial) that somebody writes."), "{rendered}");
        assert!(rendered.contains("The term comes from a word for weighing."), "{rendered}");
        assert_eq!(page::write("deprecation", &words["deprecation"], &all), "A deprecation is a rule about words.  \n[trial](/trial): A rule needs a more exact word.\n");
        let site = "[Some Site](https://example.org/) is a [Trial](/trial) that anybody can visit.\n";
        assert_eq!(page::sketch(&words["site"], &all), site);
        let read = page::read(site).unwrap();
        assert_eq!((read.thing.as_deref(), read.meaning[0].as_str()), (Some("Some Site https://example.org/"), "Some Site is a Trial that anybody can visit"));
        assert!(page::sketch(&words["exam"], &all).contains("The first [step](/step) follows an [Order](/order)."));
    }

    #[test]
    fn outside_names_and_passages_keep_their_addresses() {
        let files = BTreeMap::from([
            ("product/1", "Thing that somebody makes"),
            ("reference/1", "Product that leads to another"),
            ("item/0", "Some Name https://example.org/"),
            ("item/1", "Product that people use"),
            ("item/product/1", "[Product](https://example.org/#use) for two people"),
        ]);
        let (all, words) = library(files.keys().copied(), |p| files[p].into());
        let word = &words["item"];
        assert!(page::wrong("item", word, &all).is_empty());
        let rendered = page::write("item", word, &all);
        assert!(rendered.starts_with("[Some Name](https://example.org/): [Product](/product) that people use.  \n"));
        assert!(rendered.contains("[product](/product): [Product](https://example.org/#use) for two people."));
    }

    #[test]
    fn requirements_survive_publication() {
        for (sign, op) in [("and", "&"), ("or", "|")] {
            let text = format!("[{sign}](/{sign})  \n    [Predicate](/predicate) that needs a yes from ready {sign} idle");
            assert_eq!(write(&requirements(&format!("[{sign}](/{sign})\nPredicate, spry needs a yes from ready {sign} idle")).unwrap()), format!("ready {op} idle"));
            assert_eq!(write(&requirements(&text).unwrap()), format!("ready {op} idle"));
        }
        assert!(requirements("[or](/or)\n[Statement](/statement) about a choice").is_none());
    }

    #[test]
    #[should_panic(expected = "invalid predicate list")]
    fn wrong_join_fails() {
        requirements("[and](/and)\n[Predicate](/predicate) that needs a yes from ready or idle");
    }
}
