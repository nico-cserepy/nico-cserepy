use std::{collections::{BTreeMap, BTreeSet}, env, io::Write, process::{Command, Stdio, exit}};

/// Two spaces before the end of a line tell a browser to begin a new line there.
const END: &str = "  \n";
/// A page looks like code: each line below a name stands four spaces further in, and one empty line stands between two names.
/// A browser drops ordinary spaces, so these are the ones that it keeps.
const IN: &str = "\u{a0}\u{a0}\u{a0}\u{a0}";
const GAP: &str = "\n\n";
/// The form of a page. Each rule is one line, and a change of one of them changes every page and no statement.
fn head(word: &str, outside: Option<&String>, meaning: &str) -> String { let (name, address) = title(word, outside); format!("[{name}]({}){END}{IN}{meaning}", address.unwrap_or(&format!("/{word}"))) }
fn above(word: &str, text: &str) -> String { format!("[{}](/{word}){END}{text}", title(word, None).0) }
fn fence(code: &str) -> String { format!("```rust\n{code}\n```") }
fn whole(first: String, past: Option<String>, blocks: Vec<String>, code: Option<String>) -> String { [first].into_iter().chain(past).chain(blocks).chain(code).collect::<Vec<_>>().join(GAP) + "\n" }
/// What the definition names comes first, then what many pages use. A recommendation ends the page because it weighs what stands above it.
fn rank(word: &str, meaning: &str, uses: &BTreeMap<String, usize>) -> (bool, usize, usize, String) { (word == "recommendation", mention(meaning, &title(word, None).0).map_or(usize::MAX, |m| m.0), usize::MAX - uses.get(word).unwrap_or(&0), word.into()) }

/// The name that a reader sees, and the address of something from outside.
pub fn title<'a>(word: &str, outside: Option<&'a String>) -> (String, Option<&'a str>) { match outside { Some(thing) => { let (name, address) = thing.rsplit_once(' ').unwrap(); (name.into(), Some(address)) } None => (word.rsplit('/').next().unwrap().replace('-', " "), None) } }
/// The place where a text first names a term, in the singular or the plural, and outside of every link.
pub fn mention(text: &str, name: &str) -> Option<(usize, usize)> {
    let (small, name) = (text.to_ascii_lowercase(), name.to_ascii_lowercase());
    let forms = [Some(name.clone()), Some(format!("{name}s")), Some(format!("{name}es")), name.strip_suffix('y').map(|n| format!("{n}ies")), name.strip_suffix("ix").map(|n| format!("{n}ices"))];
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-');
    let free = |from: usize, to: usize| !part(small[..from].chars().next_back()) && !part(small[to..].chars().next()) && small[..from].matches('`').count() % 2 == 0 && small[..from].rfind('[').is_none_or(|open| small[open..].find(')').is_some_and(|end| open + end < from));
    forms.iter().flatten().flat_map(|form| small.match_indices(form.as_str()).map(|(at, _)| (at, at + form.len())).collect::<Vec<_>>()).filter(|(from, to)| free(*from, *to)).min()
}
/// A text without its links, and the terms to which they lead.
pub fn plain(text: &str) -> (String, Vec<String>) {
    let (mut out, mut rest, mut found) = (String::new(), text, vec![]);
    while let Some(at) = rest.find("](/") {
        let (Some(open), Some(end)) = (rest[..at].rfind('['), rest[at..].find(')')) else { break };
        out += &rest[..open]; out += &rest[open + 1..at]; found.push(rest[at + 3..at + end].into()); rest = &rest[at + end + 1..];
    }
    (out + rest, found)
}
/// Every line says "A is a B that C". The line above it holds A, so the line begins with the term B without an article and has no period.
fn role(line: &str) -> String {
    let line = ["a ", "an ", "the ", "A ", "An ", "The "].iter().find_map(|a| line.strip_prefix(a)).unwrap_or(line).trim_end_matches('.');
    let mut signs = line.chars(); signs.next().map_or(String::new(), |c| c.to_uppercase().chain(signs).collect())
}
/// The longest term with which a line begins. Only what the dictionary defines itself is a term.
fn term<'a>(line: &str, all: &'a Library) -> Option<&'a String> {
    let line = line.to_lowercase();
    all.words.iter().filter(|w| !all.outside.contains_key(*w)).filter(|w| line.strip_prefix(title(w, None).0.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with(' '))).max_by_key(|w| w.len())
}
/// A line that leads to one passage from outside: the term, the address and the rest.
fn passage(line: &str) -> Option<(&str, &str, &str)> { let (name, rest) = line.strip_prefix('[')?.split_once("](https://")?; let (address, rest) = rest.split_once(')')?; Some((name, address, rest)) }
/// The first term of a line has a capital letter, because it stands for all things that play this role, and it is the only link.
fn begin(line: &str, all: &Library) -> String {
    if passage(line).is_some() { return line.into() }
    term(line, all).map_or(line.into(), |w| { let end = title(w, None).0.len(); format!("[{}](/{w}){}", &line[..end], &line[end..]) })
}
/// A page whose code is nothing but arms of a macro makes its word a keyword. Each arm begins with the parts that it expects.
pub fn keyword(code: &str) -> bool { !code.is_empty() && code.lines().all(|l| l.starts_with(['$', '[']) && l.contains(" => ")) }
/// A definition begins like every other line, and each keyword in it is a link too. So a reader sees which words count for its code.
fn define(line: &str, all: &Library) -> String {
    let line = begin(line, all);
    let (first, rest) = line.split_at(if line.starts_with('[') { line.find(')').map_or(0, |e| e + 1) } else { 0 });
    first.to_string() + &rest.split(' ').map(|w| if all.keywords.contains(w) { format!("[{w}](/{w})") } else { w.into() }).collect::<Vec<_>>().join(" ")
}
fn rows(lines: &[String], all: &Library) -> String { lines.iter().map(|l| IN.to_string() + &begin(&role(l), all)).collect::<Vec<_>>().join(END) }

pub fn simple(line: &str) -> bool {
    let line = passage(line).map_or(line.to_string(), |(name, _, rest)| format!("{name}{rest}"));
    let text: String = line.split('`').step_by(2).collect();
    line.split(' ').count() <= 25 && text.chars().all(|c| c.is_alphanumeric() || " '-".contains(c))
}
/// Everything that keeps a page from being a page.
pub fn wrong(name: &str, word: &Word, all: &Library) -> Vec<String> {
    let mut found = vec![];
    if word.thing.is_none() && name.contains('-') { found.push(format!("{name} is a term with more than one word")) }
    let meaning = word.meaning.join(" ");
    if term(&meaning, all).is_none_or(|t| t == name) { found.push(format!("{name} is not defined by another term: {meaning}")) }
    for block in word.blocks.keys().filter(|b| !all.words.contains(*b) || all.outside.contains_key(*b)) { found.push(format!("{name} has a section that is no term: {block}")) }
    for line in word.blocks.values().flatten() {
        let (start, linked) = passage(line).map_or((line.as_str(), false), |p| (p.0, true));
        if term(start, all).is_none() || line.starts_with(char::is_lowercase) { found.push(format!("{name} has a line without a term at its start: {line}")) }
        if linked != word.thing.is_some() { found.push(format!("{name} has a line that {}: {line}", if linked { "leads outside" } else { "leads to nothing that was said" })) }
        if line.matches("](").count() > usize::from(linked) { found.push(format!("{name} has a line with more than one link: {line}")) }
    }
    found.extend(word.meaning.iter().chain(word.blocks.values().flatten()).filter(|l| !simple(l)).map(|l| format!("{name} has a line that is not simple: {l}")));
    found
}
/// The terms that explain each other in a circle. Every dictionary has one such circle, and more of them would leave words without a meaning.
pub fn circles(meanings: &BTreeMap<String, String>, all: &Library) -> BTreeSet<Vec<String>> {
    let next: BTreeMap<&String, &String> = meanings.iter().filter(|m| !all.outside.contains_key(m.0)).filter_map(|(w, m)| Some((w, term(m, all)?))).collect();
    next.keys().filter_map(|w| {
        let mut path = vec![*w];
        while let Some(to) = next.get(path.last().unwrap()) {
            if let Some(at) = path.iter().position(|p| p == to) { let mut circle: Vec<String> = path[at..].iter().map(|p| p.to_string()).collect(); circle.sort(); return Some(circle) }
            path.push(to);
        }
        None
    }).collect()
}

/// The first block says what kind of thing the page is about and tells its past: a word, or something from outside.
pub const KINDS: [&str; 4] = [PAST, "spec", "product", "service"];
pub const PAST: &str = "term";
pub const CODE: &str = "code";
/// The page that a reader sees before any other.
pub const FIRST: &str = "tautonym";
#[derive(Default)]
pub struct Word { pub thing: Option<String>, pub meaning: Vec<String>, pub blocks: BTreeMap<String, Vec<String>>, pub code: String }
#[derive(Default)]
pub struct Library { pub words: BTreeSet<String>, pub uses: BTreeMap<String, usize>, pub outside: BTreeMap<String, String>, pub keywords: BTreeSet<String>, pub parts: BTreeMap<String, BTreeSet<String>> }
impl Library { pub fn add(&mut self, word: &str, block: &str) { if block == CODE || KINDS.contains(&block) { return } if self.parts.entry(word.into()).or_default().insert(block.into()) { *self.uses.entry(block.into()).or_default() += 1 } } }

/// The block that tells the past, if the page has one.
fn kind(word: &Word) -> Option<&str> { KINDS.into_iter().find(|k| word.blocks.contains_key(*k)) }
pub fn write(name: &str, word: &Word, all: &Library) -> String {
    let meaning = role(&word.meaning.join(" "));
    let first = kind(word);
    let mut order: Vec<&String> = word.blocks.keys().filter(|w| Some(w.as_str()) != first).collect();
    order.sort_by_key(|w| rank(w, &meaning, &all.uses));
    let block = |w: &str| above(w, &rows(&word.blocks[w], all));
    whole(head(name, word.thing.as_ref(), &define(&meaning, all)), first.map(block), order.into_iter().map(|w| block(w)).collect(), Some(above(CODE, &fence(&word.code))).filter(|_| !word.code.is_empty()))
}
/// The first line of a page: its name, its address and the definition, if it stands there too.
fn first(line: &str) -> Option<(String, String, Option<String>)> {
    let (name, rest) = line.strip_prefix('[')?.split_once("](")?;
    let (address, rest) = rest.split_once(')')?;
    (address == "/term" || address.starts_with("https://") || address.strip_prefix('/') == Some(name.to_lowercase().replace(' ', "-").as_str())).then_some(())?;
    if rest.is_empty() { return Some((name.into(), address.into(), None)) }
    Some((name.into(), address.into(), Some(plain(rest.strip_prefix(": ")?).0)))
}
pub fn read(text: &str) -> Option<(String, Word)> {
    let text = &text.replace("\n\n\u{a0}\n\n", GAP).replace('\u{a0}', "").replace(END, "\n");
    let mut word = Word::default();
    let mut folder = String::new();
    let (text, code) = match text.trim_end().split_once("\n\n[code](/code)\n```rust\n").or(text.trim_end().split_once("\n\n```rust\n")) { Some((t, c)) => (t, c.strip_suffix("\n```")?), None => (text.trim_end(), "") };
    word.code = code.into();
    for (at, part) in text.split("\n\n").enumerate() {
        let lines: Vec<&str> = part.lines().collect();
        if lines.iter().any(|l| l.starts_with("```")) { return None }
        if at == 0 {
            let (name, address, meaning) = first(lines.first()?)?;
            folder = name.to_lowercase().replace(' ', "-");
            word.meaning = meaning.into_iter().chain(lines[1..].iter().map(|l| role(&plain(l).0))).collect();
            if address.starts_with("https://") { word.thing = Some(format!("{name} {address}")) }
            continue;
        }
        let above = lines.first()?.strip_prefix('[').and_then(|l| l.strip_suffix(')')).and_then(|l| l.split_once("](/")).filter(|l| !l.1.contains([')', ' ']));
        let (said, terms) = plain(&lines[usize::from(above.is_some())..].join("\n"));
        if said.is_empty() { return None }
        let place = match above { Some(l) => l.1.to_string(), None => (at == 1 && terms.is_empty()).then(|| PAST.into())? };
        word.blocks.entry(place).or_default().extend(said.lines().map(role));
    }
    Some((folder, word)).filter(|f| !f.1.meaning.is_empty())
}
pub fn atoms(folder: &str, word: &Word) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = word.thing.iter().map(|t| (format!("{folder}/0"), t.clone())).collect();
    all.extend(word.meaning.iter().enumerate().map(|(i, s)| (format!("{folder}/{}", i + 1), s.clone())));
    all.extend(word.blocks.iter().flat_map(|(b, l)| l.iter().enumerate().map(move |(i, s)| (format!("{folder}/{b}/{}", i + 1), s.clone()))));
    all.extend(Some((format!("{folder}/code/0"), word.code.clone())).filter(|c| !c.1.is_empty()));
    all
}

/// What no stranger may see: the home folder of a computer or the mail address of a person. A sign alone, as in this line of code, is none.
pub fn hidden(text: &str) -> bool {
    let sign = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
    text.split_whitespace().any(|word| ["/Users/", "/home/"].iter().any(|home| word.split_once(home).is_some_and(|(before, after)| !sign(before.chars().next_back()) && sign(after.chars().next()))) || word.split_once('@').is_some_and(|(name, place)| sign(name.chars().next_back()) && sign(place.chars().next()) && place.split_once('.').is_some_and(|(_, end)| sign(end.chars().next()))))
}
pub fn git(args: &[&str], input: &[u8]) -> Vec<u8> {
    let mut child = Command::new("git").args(args).stdin(Stdio::piped()).stdout(Stdio::piped()).spawn().unwrap();
    let mut door = child.stdin.take().unwrap();
    let input = input.to_vec();
    let writer = std::thread::spawn(move || { door.write_all(&input).ok(); });
    let out = child.wait_with_output().unwrap();
    writer.join().unwrap();
    if !out.status.success() { exit(1) }
    out.stdout
}
pub fn contents(hashes: &[String]) -> Vec<String> {
    let out = git(&["cat-file", "--batch"], (hashes.join("\n") + "\n").as_bytes());
    let mut at = 0;
    hashes.iter().map(|_| {
        let end = at + out[at..].iter().position(|b| *b == b'\n').unwrap();
        let size: usize = std::str::from_utf8(&out[at..end]).unwrap().rsplit(' ').next().unwrap().parse().unwrap();
        at = end + size + 2;
        String::from_utf8_lossy(&out[end + 1..end + 1 + size]).into_owned()
    }).collect()
}

/// page split|make <commit> <branch> <message> [<commit to stand on>]
pub fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let list = String::from_utf8(git(&["ls-tree", "-r", &args[1]], b"")).unwrap();
    let files: Vec<(String, String, String)> = list.lines().map(|l| { let (about, path) = l.split_once('\t').unwrap(); let mut a = about.split(' '); (a.next().unwrap().into(), a.nth(1).unwrap().into(), path.into()) }).collect();
    let number = |path: &str| path.rsplit_once('/').and_then(|(f, n)| Some((f.to_string(), n.parse::<usize>().ok()?)));
    let mut gone: BTreeSet<String> = BTreeSet::new();
    let mut new: Vec<(String, String, String)> = vec![];
    if args[0] == "split" {
        let pages: Vec<_> = files.iter().filter(|f| f.2.matches('/').count() == 1 && f.2.ends_with("/AGENTS.md")).collect();
        for (file, text) in pages.iter().zip(contents(&pages.iter().map(|f| f.1.clone()).collect::<Vec<_>>())) {
            let folder = file.2.split('/').next().unwrap();
            let Some((_, word)) = read(&text) else { eprintln!("left as it is: {folder}"); continue };
            for (path, line) in atoms(folder, &word) { if !path.ends_with("/0") && !simple(&line) { eprintln!("not simple: {path}: {line}") } }
            gone.extend([file.2.clone(), format!("{folder}/README.md")]);
            new.extend(atoms(folder, &word).into_iter().map(|(p, t)| ("100644".into(), p, t + "\n")));
        }
    } else {
        let whole: BTreeSet<&str> = files.iter().filter_map(|f| f.2.strip_suffix("/1")).filter(|f| !f.contains('/')).collect();
        let old: Vec<String> = files.iter().filter_map(|f| f.2.strip_suffix("/AGENTS.md")).filter(|f| f.contains('/')).map(|f| format!("{f}/")).collect();
        let parts: Vec<_> = files.iter().filter_map(|f| number(&f.2).map(|n| (f, n))).filter(|(f, (folder, _))| whole.contains(f.2.split('/').next().unwrap()) && !old.iter().any(|o| folder.starts_with(o))).collect();
        let mut words: BTreeMap<String, Word> = BTreeMap::new();
        let mut sorted: Vec<_> = parts.iter().zip(contents(&parts.iter().map(|p| p.0.1.clone()).collect::<Vec<_>>())).collect();
        sorted.sort_by_key(|(p, _)| p.1.1);
        for ((file, (folder, n)), text) in sorted {
            gone.insert(file.2.clone());
            let text = text.trim_end().to_string();
            let (word, place) = folder.split_once('/').unwrap_or((folder, ""));
            let word = words.entry(word.into()).or_default();
            match (place, *n) { ("", 0) => word.thing = Some(text), ("", _) => word.meaning.push(text), ("code", 0) => word.code = text, _ => word.blocks.entry(place.into()).or_default().push(text) }
        }
        let mut all = Library::default();
        for (folder, word) in &words { all.words.insert(folder.clone()); if let Some(thing) = &word.thing { all.outside.insert(folder.clone(), thing.clone()); } if keyword(&word.code) { all.keywords.insert(folder.clone()); } for block in word.blocks.keys() { all.add(folder, block) } }
        for (folder, word) in &words {
            new.push(("100644".into(), format!("{folder}/AGENTS.md"), write(folder, word, &all)));
            new.push(("120000".into(), format!("{folder}/README.md"), "AGENTS.md".into()));
        }
        // The first page explains the name above it. Both files are the same blob, because a profile may not follow a link between files.
        for name in words.get(FIRST).map_or(vec![], |_| vec!["AGENTS.md", "README.md"]) { new.push(("100644".into(), name.into(), write(FIRST, &words[FIRST], &all))) }
    }
    // Every file passes here on its way to strangers, whoever has proposed it. One hidden thing stops the whole publication.
    let shown: Vec<_> = files.iter().filter(|f| !f.2.starts_with(".github/")).collect();
    let bad: Vec<&str> = shown.iter().zip(contents(&shown.iter().map(|f| f.1.clone()).collect::<Vec<_>>())).filter(|(f, text)| hidden(text) || hidden(&f.2)).map(|(f, _)| f.2.as_str()).collect();
    if !bad.is_empty() { eprintln!("not for strangers: {}", bad.join(" ")); exit(1) }
    let mut stream: Vec<u8> = vec![];
    for (i, (_, _, text)) in new.iter().enumerate() { stream.extend(format!("blob\nmark :{}\ndata {}\n{text}\n", i + 1, text.len()).bytes()) }
    let who = String::from_utf8(git(&["var", "GIT_COMMITTER_IDENT"], b"")).unwrap();
    stream.extend(format!("commit {}\ncommitter {}\ndata {}\n{}\nfrom {}\n", args[2], who.trim(), args[3].len(), args[3], args.get(4).unwrap_or(&args[1])).bytes());
    if args.len() > 4 { stream.extend(format!("merge {}^0\n", args[1]).bytes()) }
    stream.extend(b"deleteall\n");
    for (mode, hash, path) in files.iter().filter(|f| !gone.contains(&f.2)) { stream.extend(format!("M {mode} {hash} {path}\n").bytes()) }
    for (i, (mode, path, _)) in new.iter().enumerate() { stream.extend(format!("M {mode} :{} {path}\n", i + 1).bytes()) }
    stream.push(b'\n');
    git(&["-c", "core.ignorecase=false", "fast-import", "--quiet", "--force"], &stream);
    println!("{} files written, {} removed", new.len(), gone.len());
}
