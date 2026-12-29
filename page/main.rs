use std::{collections::{BTreeMap, BTreeSet}, env, io::Write, process::{Command, Stdio, exit}};

/// A draft has one sentence on each line, and two spaces before its end tell a browser to begin a new line there.
const END: &str = "  \n";
/// A reader sees a numbered list below the first sentence, so the eye finds where each statement begins and how many there are.
/// The numbers say nothing else: the statements are a set, and no file refers to a number.
fn count(lines: &[String]) -> String { lines.iter().enumerate().map(|(i, l)| format!("{}. {l}", i + 1)).collect::<Vec<_>>().join("\n") }
const GAP: &str = "\n\n";
/// The form of a page. Each rule is one line, and a change of one of them changes every page and no statement.
/// A page is a set of statements, and each one is a sentence that joins exactly two words: the role with a small letter, and what plays it with a capital one.
/// These two are its only links. If a sentence does not say its role, the role stands before it with a colon.
/// The first sentence says the type, so this role goes without saying there. If the word is somebody or something from outside, its name leads to its own place.
/// A draft marks what plays the role with a capital letter. A reader sees normal English, and the name of the file says which word is which: `game/type/act`.
pub fn line(role: &str, text: &str, all: &Library) -> String { linked(role, text, all, false) }
fn linked(role: &str, text: &str, all: &Library, draft: bool) -> String {
    let name = title(role, None).0;
    let player = passage(text).map(|p| (p.0.len(), p.0.len() + p.1.len() + p.2.len() + 12, String::new())).or(entity(text, all));
    let place = said(text, &name, player.as_ref().map_or(0..0, |p| p.0..p.1)).filter(|_| role != TYPE);
    let mut out = text.to_string();
    // The address of an outside passage keeps its letters, and only its name becomes small.
    if let Some(p) = player.as_ref().filter(|p| p.0 > 0 && !draft) { let at = p.0 + usize::from(p.2.is_empty()); let first = out[at..].chars().next().unwrap(); out.replace_range(at..at + first.len_utf8(), &first.to_lowercase().to_string()) }
    let mut links: Vec<(usize, usize, &str)> = place.iter().map(|at| (*at, at + name.len(), role)).chain(player.iter().filter(|p| !p.2.is_empty()).map(|p| (p.0, p.1, p.2.as_str()))).collect();
    // The page of a word can come later than a sentence that uses it. Until then the sentence shows the word without a link.
    // The origin of a word stands on every page, so a link to `term` or `word` there would lead nobody further.
    let link = |to: &str| draft || !all.coming.contains(to) && !(role == PAST && [PAST, "word"].contains(&to));
    links.retain(|l| link(l.2));
    links.sort();
    for (from, to, word) in links.into_iter().rev() { out = format!("{}[{}](/{word}){}", &out[..from], &out[from..to], &out[to..]) }
    if place.is_some() || role == TYPE { out + "." } else { format!("{}{}{out}.", if !link(role) { name } else { format!("[{name}](/{role})") }, if text.starts_with(char::is_lowercase) { " " } else { ": " }) }
}
/// Where a sentence first says its role: the whole word in small letters, outside of code and of the word that plays the role.
fn said(text: &str, name: &str, player: std::ops::Range<usize>) -> Option<usize> {
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '/');
    text.match_indices(name).map(|(at, _)| at).find(|at| { let end = at + name.len(); !part(text[..*at].chars().next_back()) && !part(text[end..].chars().next()) && text[..*at].matches('`').count() % 2 == 0 && (end <= player.start || *at >= player.end) })
}
fn fence(code: &str) -> String { format!("[{CODE}](/{CODE}){END}```rust\n{code}\n```") }
/// The order of the sentences is a story, and whoever proposes the page tells it. The set itself has no order, so it does not store one.
/// What no story names comes after the rest, sorted as JSON sorts it in its canonical form. Code comes last, because it needs more than one line.
pub fn pairs(word: &Word) -> Vec<(String, String)> {
    let mut all: BTreeMap<&str, Vec<String>> = word.blocks.iter().map(|(role, lines)| (role.as_str(), lines.clone())).collect();
    if !word.meaning.is_empty() { all.entry(TYPE).or_default().insert(0, word.meaning.join(" ")) }
    let mut all: Vec<(String, String)> = all.into_iter().flat_map(|(role, lines)| lines.into_iter().map(move |l| (role.to_string(), l))).collect();
    all.sort_by_key(|p| (p.0 != TYPE, word.order.iter().position(|r| *r == p.0).unwrap_or(word.order.len())));
    all
}
/// A sentence as a reader hears it: without links, without the space around it and without its period.
pub fn heard(line: &str) -> String {
    let (mut out, mut rest) = (String::new(), line);
    while let Some(at) = rest.find("](") {
        let (Some(open), Some(end)) = (rest[..at].rfind('['), rest[at..].find(')')) else { break };
        out += &rest[..open]; out += &rest[open + 1..at]; rest = &rest[at + end + 1..];
    }
    let line = out + rest;
    let line = line.trim();
    let line = line.split_once(". ").filter(|l| l.0.bytes().all(|c| c.is_ascii_digit())).map_or(line, |l| l.1);
    line.trim_end_matches('.').to_string()
}
/// The commits tell the story of a page. The message that says the largest part of its sentences decides the order, and the newest one of several.
pub fn tell<'a>(commit: &str, words: impl Iterator<Item = &'a mut Word>, all: &Library) {
    let messages = String::from_utf8_lossy(&git(&["log", "-z", "--format=%B", commit], b"")).into_owned();
    let mut places: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    for (age, message) in messages.split('\0').enumerate() { for (at, text) in message.lines().enumerate().filter(|l| !l.1.trim().is_empty()) { places.entry(heard(text)).or_default().push((age, at)) } }
    for word in words {
        let mut told: BTreeMap<usize, Vec<(usize, String)>> = BTreeMap::new();
        for (role, text) in pairs(word) { for (age, at) in places.get(&heard(&line(&role, &text, all))).into_iter().flatten() { told.entry(*age).or_default().push((*at, role.clone())) } }
        let Some(mut story) = told.into_iter().rev().max_by_key(|t| t.1.len()).map(|t| t.1).filter(|s| s.len() > 1) else { continue };
        story.sort(); word.order = story.into_iter().map(|s| s.1).collect();
    }
}

/// The name that a reader sees, and the address of something from outside.
pub fn title<'a>(word: &str, outside: Option<&'a String>) -> (String, Option<&'a str>) { match outside { Some(thing) => { let (name, address) = thing.rsplit_once(' ').unwrap(); (name.into(), Some(address)) } None => (word.rsplit('/').next().unwrap().replace('-', " "), None) } }
/// A text without its links, and the terms to which they lead.
pub fn plain(text: &str) -> (String, Vec<String>) {
    let (mut out, mut rest, mut found) = (String::new(), text, vec![]);
    while let Some(at) = rest.find("](/") {
        let (Some(open), Some(end)) = (rest[..at].rfind('['), rest[at..].find(')')) else { break };
        out += &rest[..open]; out += &rest[open + 1..at]; found.push(rest[at + 3..at + end].into()); rest = &rest[at + end + 1..];
    }
    (out + rest, found)
}
/// The longest term with which a line begins. Only what the dictionary defines itself is a term.
fn term<'a>(line: &str, all: &'a Library) -> Option<&'a String> {
    let line = line.to_lowercase();
    all.words.iter().filter(|w| !all.outside.contains_key(*w)).filter(|w| line.strip_prefix(title(w, None).0.as_str()).is_some_and(|rest| rest.is_empty() || rest.starts_with([' ', ',']))).max_by_key(|w| w.len())
}
/// Where a statement leads to one passage from outside: the text before it, the word, the address and the rest.
fn passage(line: &str) -> Option<(&str, &str, &str, &str)> { let (left, rest) = line.split_once("](https://")?; let (before, name) = left.rsplit_once('[')?; let (address, rest) = rest.split_once(')')?; Some((before, name, address, rest)) }
/// The words with a capital letter that the dictionary defines itself, and where each of them begins and ends.
/// The name of a language always has this letter, so there the letter says nothing about who plays the role.
fn players(line: &str, all: &Library) -> Vec<(usize, usize, String)> {
    let starts = std::iter::once(0).chain(line.match_indices(' ').map(|(at, _)| at + 1));
    let mut found: Vec<_> = starts.filter(|at| line[*at..].starts_with(char::is_uppercase)).filter_map(|at| term(&line[at..], all).map(|w| (at, at + title(w, None).0.len(), w.clone()))).collect();
    if found.iter().any(|p| !all.tongues.contains(&p.2)) { found.retain(|p| !all.tongues.contains(&p.2)) }
    found
}
/// The word that plays the role. Every sentence begins with a capital letter, so its first word counts only if no other one has such a letter.
pub fn entity(line: &str, all: &Library) -> Option<(usize, usize, String)> {
    let found = players(line, all);
    found.iter().find(|p| p.0 > 0).or(found.first()).cloned()
}
fn begin(line: &str, all: &Library) -> String {
    if passage(line).is_some() || line.starts_with('[') { return line.into() }
    entity(line, all).map_or(line.into(), |(from, to, w)| format!("{}[{}](/{w}){}", &line[..from], &line[from..to], &line[to..]))
}
/// A page whose code is nothing but arms of a macro makes its word a keyword. Each arm begins with the parts that it expects.
pub fn keyword(code: &str) -> bool { !code.is_empty() && code.lines().all(|l| l.starts_with(['$', '[']) && l.contains(" => ")) }
/// A definition as the build reads it: each keyword in it is a link too, because these words count for its code. A page shows only the two links of a statement.
pub fn define(line: &str, all: &Library) -> String {
    let line = begin(line, all);
    let (first, rest) = line.split_at(line.find("](").and_then(|at| line[at..].find(')').map(|e| at + e + 1)).unwrap_or(0));
    first.to_string() + &rest.split(' ').map(|w| if all.keywords.contains(w) { format!("[{w}](/{w})") } else { w.into() }).collect::<Vec<_>>().join(" ")
}

pub fn simple(line: &str) -> bool {
    let line = passage(line).map_or(line.to_string(), |(before, name, _, rest)| format!("{before}{name}{rest}"));
    let text: String = line.split('`').step_by(2).collect();
    line.split(' ').count() <= 25 && text.chars().all(|c| c.is_alphanumeric() || " '-,".contains(c))
}
/// Everything that keeps a page from being a page.
pub fn wrong(name: &str, word: &Word, all: &Library) -> Vec<String> {
    let mut found = vec![];
    if word.thing.is_none() && name.contains('-') { found.push(format!("{name} is a term with more than one word")) }
    let meaning = word.meaning.join(" ");
    if entity(&meaning, all).is_none_or(|e| e.2 == name) { found.push(format!("{name} is not defined by another term: {meaning}")) }
    for block in word.blocks.keys().filter(|b| !all.words.contains(*b) || all.outside.contains_key(*b)) { found.push(format!("{name} has a section that is no term: {block}")) }
    for line in word.blocks.values().flatten() {
        let linked = passage(line).is_some();
        if passage(line).map_or(entity(line, all).is_none(), |p| term(p.1, all).is_none() || !p.1.starts_with(char::is_uppercase)) { found.push(format!("{name} has a line in which nothing with a capital letter plays the role: {line}")) }
        if linked != word.thing.is_some() { found.push(format!("{name} has a line that {}: {line}", if linked { "leads outside" } else { "leads to nothing that was said" })) }
        if !linked && players(line, all).iter().filter(|p| p.0 > 0).count() > 1 { found.push(format!("{name} has a line with a capital letter for more than one word: {line}")) }
        if line.matches("](").count() > usize::from(linked) { found.push(format!("{name} has a line with more than one link: {line}")) }
    }
    for (role, text) in &pairs(word) {
        let (player, said) = stored(text, all);
        if draft(&said, role, &player) != *text { found.push(format!("{name} has a line that says {player} before the place where it plays the role: {text}")) }
    }
    found.extend(word.meaning.iter().chain(word.blocks.values().flatten()).filter(|l| !simple(l)).map(|l| format!("{name} has a line that is not simple: {l}")));
    found
}
/// The terms that explain each other in a circle. Every dictionary has one such circle, and more of them would leave words without a meaning.
pub fn circles(meanings: &BTreeMap<String, String>, all: &Library) -> BTreeSet<Vec<String>> {
    let next: BTreeMap<&String, &String> = meanings.iter().filter(|m| !all.outside.contains_key(m.0)).filter_map(|(w, m)| Some((w, all.words.get(&entity(m, all)?.2)?))).collect();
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
/// The role of the sentence that says why no new definition should use a word.
pub const OLD: &str = "deprecation";
/// The role of what used to be the definition, and the role of the address of something from outside.
pub const TYPE: &str = "type";
pub const SOURCE: &str = "reference";
/// The path that makes a word the name of a language.
pub const TONGUE: &str = "type/language";
/// The page that a reader sees before any other.
pub const FIRST: &str = "tautonym";
#[derive(Default)]
pub struct Word { pub thing: Option<String>, pub meaning: Vec<String>, pub blocks: BTreeMap<String, Vec<String>>, pub code: String, pub order: Vec<String> }
#[derive(Default)]
pub struct Library { pub words: BTreeSet<String>, pub uses: BTreeMap<String, usize>, pub outside: BTreeMap<String, String>, pub keywords: BTreeSet<String>, pub parts: BTreeMap<String, BTreeSet<String>>, pub coming: BTreeSet<String>, pub old: BTreeMap<String, String>, pub tongues: BTreeSet<String> }
impl Library {
    /// The words that the names of the files use although no page explains them yet.
    pub fn expect(&mut self, paths: &[&str]) {
        let there: BTreeSet<&str> = paths.iter().filter_map(|p| p.split_once('/')).map(|p| p.0).collect();
        for (_, path) in sentences(paths.iter().copied()) { for word in path.split('/').filter(|w| !there.contains(w) && !w.bytes().all(|c| c.is_ascii_digit())) { self.words.insert(word.into()); self.coming.insert(word.into()); } }
    }
    pub fn add(&mut self, word: &str, block: &str) { if block == CODE || KINDS.contains(&block) { return } if self.parts.entry(word.into()).or_default().insert(block.into()) { *self.uses.entry(block.into()).or_default() += 1 } } }

/// A page as a reader sees it. The page of deprecations also lists every deprecated word with its reason, which stands on the page of that word.
pub fn write(name: &str, word: &Word, all: &Library) -> String {
    let list: Vec<String> = all.old.iter().filter(|_| name == OLD).map(|(old, why)| format!("[{old}](/{old}): {why}.")).collect();
    let text = page(word, all, false);
    if list.is_empty() { text } else { text + "\n" + &count(&list) + "\n" }
}
/// The form in which somebody writes a page and `read` takes it: what plays the role has a capital letter there.
pub fn sketch(word: &Word, all: &Library) -> String { page(word, all, true) }
fn page(word: &Word, all: &Library, draft: bool) -> String {
    let mut lines: Vec<String> = pairs(word).iter().map(|(role, text)| linked(role, text, all, draft)).collect();
    if let (Some((name, address)), Some(first)) = (word.thing.as_ref().and_then(|t| t.rsplit_once(' ')), lines.first_mut()) { *first = format!("[{name}]({address}){}", first.strip_prefix(name).map_or(format!(": {first}"), String::from)) }
    let text = if draft || lines.len() < 2 { lines.join(END) } else { lines[0].clone() + GAP + &count(&lines[1..]) };
    [text].into_iter().chain(Some(fence(&word.code)).filter(|_| !word.code.is_empty())).collect::<Vec<_>>().join(GAP) + "\n"
}
/// The role and the plain sentence of one line. The link with a small letter names the role, and a line without such a link says the type.
fn sentence(line: &str) -> Option<(String, String)> {
    let line = line.trim().trim_end_matches('.');
    let (text, mut found) = plain(line);
    if let Some((name, rest)) = line.strip_prefix('[').and_then(|l| l.split_once("](/")) { if let Some((role, rest)) = rest.split_once("): ") { if name.replace(' ', "-") == role { return Some((role.into(), plain(rest).0)) } } }
    found.retain(|w| line.contains(&format!("[{}](/{w})", title(w, None).0)));
    if found.is_empty() { return (!plain(line).1.is_empty()).then(|| (TYPE.into(), own(&text).map_or(text.clone(), |(_, rest)| rest))) }
    (found.len() == 1).then(|| (found.remove(0), text))
}
/// The name of somebody or something from outside with its address, if a line begins with it, and the line without this link.
fn own(line: &str) -> Option<(String, String)> { passage(line).filter(|p| p.0.is_empty()).map(|(_, name, address, rest)| (format!("{name} https://{address}"), format!("{name}{rest}"))) }
pub fn read(text: &str) -> Option<Word> {
    let mut word = Word::default();
    let (text, code) = match text.trim_end().split_once("\n\n[code](/code)") { Some((t, c)) => (t, c.trim_start().strip_prefix("```rust\n")?.strip_suffix("\n```")?), None => (text.trim_end(), "") };
    word.code = code.into();
    for line in text.lines() {
        let (role, text) = sentence(line)?;
        word.order.push(role.clone());
        if role == TYPE { word.thing = own(line.trim()).map(|o| o.0) }
        if role == TYPE && word.meaning.is_empty() { word.meaning.push(text) } else { word.blocks.entry(role).or_default().push(text) }
    }
    Some(word).filter(|w| !w.meaning.is_empty())
}
/// The word that plays the role of a draft sentence, and the sentence in normal English.
fn stored(line: &str, all: &Library) -> (String, String) {
    let (at, name) = match (passage(line), entity(line, all)) { (Some(p), _) => (if p.0.is_empty() { 0 } else { p.0.len() + 1 }, term(p.1, all).cloned().unwrap_or("1".into())), (_, Some(e)) => (e.0, e.2), _ => return ("1".into(), line.into()) };
    (name, if at == 0 { line.into() } else { line[..at].to_string() + &line[at..at + 1].to_lowercase() + &line[at + 1..] })
}
/// The draft form of a stored sentence: the word that the file name gives gets its capital letter back.
fn draft(line: &str, role: &str, name: &str) -> String {
    let name = title(name, None).0;
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '/');
    if line.to_lowercase().trim_start_matches('[').strip_prefix(&name).is_some_and(|rest| !part(rest.chars().next())) { return line.into() }
    let inside = passage(line).map_or(0..line.len(), |p| p.0.len() + 1..p.0.len() + 1 + p.1.len());
    let found = said(line, &name, usize::MAX..usize::MAX).into_iter().chain(line.match_indices(&name).map(|m| m.0)).find(|at| inside.contains(at) && role != name);
    found.map_or(line.into(), |at| line[..at].to_string() + &line[at..at + 1].to_uppercase() + &line[at + 1..])
}
/// Puts one file of the dictionary into its page: `0` is the address of something from outside, `code/0` the code, and every other file one sentence.
/// Its path holds the role and what plays it. An older sentence has a number there and keeps its capital letter until somebody writes its page again.
pub fn place(word: &mut Word, path: &str, text: String) {
    match path.split_once('/').map_or(("", path), |p| p) {
        ("", "0") => word.thing = Some(text),
        (CODE, "0") => word.code = text,
        ("", _) => word.meaning.push(text),
        (role, name) => { let text = if name.bytes().all(|c| c.is_ascii_digit()) { text } else { draft(&text, role, name) }; if role == TYPE { word.meaning.push(text) } else { word.blocks.entry(role.into()).or_default().push(text) } }
    }
}
/// The files of a commit that hold a sentence, each with its word and the path inside of it. A word whose type is not there yet has only older texts.
pub fn sentences<'a>(paths: impl Iterator<Item = &'a str> + Clone) -> Vec<(&'a str, &'a str)> {
    let number = |name: &str| !name.is_empty() && name.bytes().all(|c| c.is_ascii_digit());
    let old: BTreeSet<&str> = paths.clone().filter_map(|p| p.strip_suffix("/1")).filter(|w| !w.contains('/')).collect();
    let new: BTreeSet<&str> = paths.clone().filter_map(|p| p.split_once('/')).filter(|p| !old.contains(p.0) && p.1.strip_prefix("type/").is_some_and(|n| !n.contains(['/', '.']) && !number(n))).map(|p| p.0).collect();
    let mut found: Vec<_> = paths.filter_map(|p| p.split_once('/')).filter(|(word, path)| {
        let (role, name) = path.split_once('/').unwrap_or(("", path));
        if new.contains(word) { *path == "0" || *path == "code/0" || !role.is_empty() && !name.contains(['/', '.']) } else { old.contains(word) && number(name) && (name != "0" || role.is_empty() || role == CODE) }
    }).collect();
    found.sort_by_key(|(word, path)| (*word, path.rsplit('/').next().unwrap().parse::<usize>().unwrap_or(0)));
    found
}
pub fn atoms(folder: &str, word: &Word, words: &Library) -> Vec<(String, String)> {
    let mut all: Vec<(String, String)> = word.thing.iter().map(|t| (format!("{folder}/0"), t.clone())).collect();
    let file = |role: &str, line: &str| { let (name, line) = stored(line, words); (format!("{folder}/{role}/{name}"), line) };
    all.extend(word.meaning.iter().map(|l| file(TYPE, l)));
    all.extend(word.blocks.iter().flat_map(|(role, lines)| lines.iter().map(|l| file(role, l)).collect::<Vec<_>>()));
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

/// page make <commit> <branch> <message> [<commit to stand on>]
pub fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    let list = String::from_utf8(git(&["ls-tree", "-r", &args[1]], b"")).unwrap();
    let files: Vec<(String, String, String)> = list.lines().map(|l| { let (about, path) = l.split_once('\t').unwrap(); let mut a = about.split(' '); (a.next().unwrap().into(), a.nth(1).unwrap().into(), path.into()) }).collect();
    let mut gone: BTreeSet<String> = BTreeSet::new();
    let mut new: Vec<(String, String, String)> = vec![];
    let blobs: BTreeMap<&str, &str> = files.iter().map(|f| (f.2.as_str(), f.1.as_str())).collect();
    let parts = sentences(blobs.keys().copied());
    let paths: Vec<String> = parts.iter().map(|(word, path)| format!("{word}/{path}")).collect();
    let mut words: BTreeMap<String, Word> = BTreeMap::new();
    for ((word, path), text) in parts.iter().zip(contents(&paths.iter().map(|p| blobs[p.as_str()].to_string()).collect::<Vec<_>>())) { place(words.entry(word.to_string()).or_default(), path, text.trim_end().into()) }
    gone.extend(paths);
    let mut all = Library::default();
    for (folder, word) in &words { all.words.insert(folder.clone()); if let Some(thing) = &word.thing { all.outside.insert(folder.clone(), thing.clone()); } if keyword(&word.code) { all.keywords.insert(folder.clone()); } for block in word.blocks.keys() { all.add(folder, block) } }
    for (folder, path) in &parts { if path.split_once('/').is_some_and(|p| p.0 == OLD) { let why = words[*folder].blocks[OLD].join(". "); let (_, why) = stored(&why, &all); all.old.insert(folder.to_string(), why); } }
    all.tongues = parts.iter().filter(|p| p.1 == TONGUE).map(|p| p.0.to_string()).collect();
    all.expect(&blobs.keys().copied().collect::<Vec<_>>());
    tell(&args[1], words.values_mut(), &all);
    for (folder, word) in &words {
        new.push(("100644".into(), format!("{folder}/AGENTS.md"), write(folder, word, &all)));
        new.push(("120000".into(), format!("{folder}/README.md"), "AGENTS.md".into()));
    }
    // The first page explains the name above it. Both files are the same blob, because a profile may not follow a link between files.
    for name in words.get(FIRST).map_or(vec![], |_| vec!["AGENTS.md", "README.md"]) { new.push(("100644".into(), name.into(), write(FIRST, &words[FIRST], &all))) }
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
