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
    if let Some(p) = player.as_ref().filter(|p| p.0 > 0 && !draft) { let at = p.0 + usize::from(p.2.is_empty()); let first = out[at..].chars().next().unwrap(); let named = out[at..].chars().take_while(|c| c.is_alphanumeric()).filter(|c| c.is_uppercase()).count() > 1; if !named { out.replace_range(at..at + first.len_utf8(), &first.to_lowercase().to_string()) } }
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
/// The sentences of a message, each on one line again. A merge breaks long lines, and the rest of a sentence never begins like a new entry.
fn whole(message: &str) -> Vec<String> {
    let entry = |l: &str| l.starts_with(['#', '-', '>', '+', '↑', '↓', '*']) || l.split_once(". ").is_some_and(|n| n.0.bytes().all(|c| c.is_ascii_digit()));
    let mut all: Vec<String> = vec![String::new()];
    for line in message.lines().map(str::trim) {
        let last = all.last_mut().unwrap();
        if line.is_empty() || last.is_empty() || entry(line) { all.push(line.into()) } else { last.push(' '); last.push_str(line) }
    }
    all
}
/// Puts the sentences of a source behind the sentence to which they led.
fn follow(commit: &str, words: &mut [&mut Word]) {
    let list = String::from_utf8(git(&["-c", "core.quotepath=off", "ls-tree", "-r", "--full-tree", "--name-only", commit], b"")).unwrap();
    let from: Vec<(&str, (String, String))> = list.lines().filter_map(|p| led(p).map(|l| (p, l))).collect();
    let read = |paths: Vec<String>| contents(&paths.iter().map(|p| format!("{commit}:{p}")).collect::<Vec<_>>());
    for ((said, theirs), (_, (_, address))) in read(from.iter().map(|f| f.1.0.clone()).collect()).iter().zip(read(from.iter().map(|f| f.0.to_string()).collect())).zip(&from) {
        let entry = (said.trim_end().to_lowercase(), address.clone(), theirs.trim_end().to_string());
        for word in words.iter_mut().filter(|w| !w.led.contains(&entry) && w.meaning.iter().chain(w.blocks.values().flatten()).any(|t| t.to_lowercase() == entry.0)) { word.led.push(entry.clone()) }
    }
}
/// The commits tell the story of a page. The message that says the largest part of its sentences decides the order, and the newest one of several.
pub fn tell<'a>(commit: &str, words: impl Iterator<Item = &'a mut Word>, all: &Library) {
    let mut words: Vec<&mut Word> = words.collect();
    follow(commit, &mut words);
    let messages = String::from_utf8_lossy(&git(&["log", "-z", "--format=%B", commit], b"")).into_owned();
    let mut places: BTreeMap<String, Vec<(usize, usize)>> = BTreeMap::new();
    for (age, message) in messages.split('\0').enumerate() { for (at, text) in message.lines().map(String::from).chain(whole(message)).enumerate().filter(|l| !l.1.trim().is_empty()) { places.entry(heard(&text)).or_default().push((age, at)) } }
    for word in words {
        let mut told: BTreeMap<usize, Vec<(usize, String)>> = BTreeMap::new();
        for (role, text) in pairs(word) { for (age, at) in places.get(&heard(&line(&role, &text, all))).into_iter().flatten() { told.entry(*age).or_default().push((*at, role.clone())) } }
        let Some(mut story) = told.into_iter().rev().max_by_key(|t| t.1.len()).map(|t| t.1).filter(|s| s.len() > 1) else { continue };
        story.sort(); word.order = story.into_iter().map(|s| s.1).collect();
    }
}

/// The name that a reader sees, and the address of something from outside.
/// A word inside of other folders begins with its widest part, and English says the narrowest part first: `type/refinement/inductive` is an inductive refinement type.
pub fn title<'a>(word: &str, outside: Option<&'a String>) -> (String, Option<&'a str>) { match outside { Some(thing) => { let (name, address) = thing.rsplit_once(' ').unwrap(); (name.into(), Some(address)) } None => (word.rsplit('/').collect::<Vec<_>>().join(" "), None) } }
/// The words that stand inside of other folders. Such a folder is a word as soon as it holds its first sentence, so the same question goes down through all folders.
pub fn deep<'a>(paths: impl Iterator<Item = &'a str>) -> BTreeSet<&'a str> {
    paths.filter_map(|p| { let mut end = p.rsplitn(3, '/'); let (kind, role, word) = (end.next()?, end.next()?, end.next()?); (role == TYPE && word.contains('/') && !kind.contains(['.', '%']) && !kind.bytes().all(|c| c.is_ascii_digit())).then_some(word) }).collect()
}
/// The word of a file and the path inside of it. The longest folder that is a word wins.
fn cut<'a>(path: &'a str, deep: &BTreeSet<&str>) -> Option<(&'a str, &'a str)> { path.rmatch_indices('/').map(|(at, _)| (&path[..at], &path[at + 1..])).find(|p| deep.contains(p.0)).or(path.split_once('/')) }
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
/// The word that plays the role inside a link to a passage. Here it can also be somebody or something from outside, under the name that people use.
fn named<'a>(name: &str, all: &'a Library) -> Option<&'a String> { term(name, all).or_else(|| all.outside.iter().find(|(word, thing)| title(word, Some(thing)).0 == name).map(|o| o.0)) }
/// Where a statement leads to one passage from outside: the text before it, the word, the address and the rest.
fn passage(line: &str) -> Option<(&str, &str, &str, &str)> { let (left, rest) = line.split_once("](https://")?; let (before, name) = left.rsplit_once('[')?; let (address, rest) = rest.split_once(')')?; Some((before, name, address, rest)) }
/// The words with a capital letter that the dictionary defines itself, and where each of them begins and ends.
/// The name of a language always has this letter, so there the letter says nothing about who plays the role.
/// A word inside the name of something from outside, as in Urban Dictionary, belongs to this name and plays no role of its own.
fn players(line: &str, all: &Library) -> Vec<(usize, usize, String)> {
    let names: Vec<_> = all.outside.values().filter_map(|t| t.rsplit_once(' ')).flat_map(|(name, _)| line.match_indices(name)).map(|(at, name)| at..at + name.len()).filter(|n| !line[n.end..].starts_with(char::is_alphanumeric)).collect();
    let starts = std::iter::once(0).chain(line.match_indices(' ').map(|(at, _)| at + 1)).filter(|at| !names.iter().any(|n| n.contains(at)));
    let mut found: Vec<_> = starts.filter(|at| line[*at..].starts_with(char::is_uppercase)).filter_map(|at| term(&line[at..], all).map(|w| (at, at + title(w, None).0.len(), w.clone()))).collect();
    if found.iter().any(|p| !all.tongues.contains(&p.2)) { found.retain(|p| !all.tongues.contains(&p.2)) }
    found
}
/// The word that plays the role. Every sentence begins with a capital letter, so its first word counts only if no other one has such a letter.
pub fn entity(line: &str, all: &Library) -> Option<(usize, usize, String)> {
    let found = players(line, all);
    // Somebody or something from outside plays the role only if no word of the dictionary does.
    let guest = || all.outside.iter().filter_map(|(word, thing)| { let name = title(word, Some(thing)).0; let at = line.find(&name).filter(|at| *at > 0 && (name.contains(' ') || name.chars().filter(|c| c.is_uppercase()).count() > 1))?; Some((at, at + name.len(), word.clone())) }).next();
    found.iter().find(|p| p.0 > 0).or(found.first()).cloned().or_else(guest)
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
/// The name of a word that the dictionary defines itself is one word, or a compound of two such names with a hyphen between them.
/// Every compound here still waits for the page of one of its halves. The principal has approved it, and it leaves this list as soon as both pages are there.
const APPROVED: [&str; 4] = ["controlled-natural-language", "impedance-mismatch", "internal-representation", "natural-language-snark"];
/// A compound joins two names that have pages of their own, and its last half says what kind it is, as in every name that English builds in this way. A half can be a compound too, so the halves make a tree.
pub fn halves(name: &str, all: &Library) -> Option<(String, String)> {
    let known = |half: &str| all.words.contains(half) && !all.coming.contains(half) && !all.outside.contains_key(half);
    name.match_indices('-').map(|(at, _)| (&name[..at], &name[at + 1..])).find(|(left, right)| known(left) && known(right)).map(|(left, right)| (left.into(), right.into()))
}
fn single(name: &str, kind: Option<&str>, all: &Library) -> bool { !name.contains('-') || APPROVED.contains(&name) || halves(name, all).is_some_and(|h| kind == Some(h.1.as_str())) }
/// The folder of somebody or something from outside: its name as people write it, with an underscore for each space. Such a name is no compound, because its words do not bring their own meaning along.
/// Older folders have small letters and hyphens until somebody moves them.
/// A word inside of other folders can be known by its first letters, and they have to be the ones of its path: `relation/equivalence/partial` is PER.
fn outside(folder: &str, thing: &str) -> bool { let name = title(folder, Some(&thing.to_string())).0; if folder.contains('/') { return name == folder.rsplit('/').filter_map(|p| p.chars().next()).collect::<String>().to_uppercase() || name.to_lowercase() == title(folder, None).0 } folder == name.replace(' ', "_") || !folder.contains('_') && folder == folder.to_lowercase() }
/// Everything that keeps a page from being a page.
pub fn wrong(name: &str, word: &Word, all: &Library) -> Vec<String> {
    let mut found = vec![];
    let meaning = word.meaning.join(" ");
    if word.thing.is_none() && !single(name, entity(&meaning, all).as_ref().map(|e| e.2.as_str()), all) { found.push(format!("{name} is no compound of two words that have a page, or its last half is not its kind")) }
    if word.thing.as_ref().map_or(name.contains('_'), |t| !outside(name, t)) { found.push(format!("{name} is not the name of something from outside with an underscore for each space")) }
    if entity(&meaning, all).is_none_or(|e| e.2 == name) { found.push(format!("{name} is not defined by another term: {meaning}")) }
    for block in word.blocks.keys().filter(|b| !all.words.contains(*b) || all.outside.contains_key(*b)) { found.push(format!("{name} has a section that is no term: {block}")) }
    for line in word.blocks.values().flatten() {
        let linked = passage(line).is_some();
        if passage(line).map_or(entity(line, all).is_none(), |p| named(p.1, all).is_none() || !p.1.starts_with(char::is_uppercase)) { found.push(format!("{name} has a line in which nothing with a capital letter plays the role: {line}")) }
        // On the page of something from outside each line shows its source: with a link, or with the sentences that stand behind it.
        let shown = linked || word.led.iter().any(|l| l.0 == line.to_lowercase());
        if linked && word.thing.is_none() || !shown && word.thing.is_some() { found.push(format!("{name} has a line that {}: {line}", if linked { "leads outside" } else { "leads to nothing that was said" })) }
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
/// The role of an older word that stood before another one and changed its sense, as com in conflict.
pub const PREFIX: &str = "prefix";
/// The language that is still alive, so a word of it can also grow from a word that this dictionary uses today.
pub const LIVING: &str = "english";
/// The languages whose words this dictionary follows. The name of each one always has a capital letter, also where its own page still waits.
pub const TONGUES: [&str; 8] = ["indoeuropean", "greek", "latin", "germanic", "norse", "french", "arabic", LIVING];
/// The file with the forms that a word had on its way through other languages.
pub const WAY: &str = "way";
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
pub struct Word { pub thing: Option<String>, pub meaning: Vec<String>, pub blocks: BTreeMap<String, Vec<String>>, pub code: String, pub order: Vec<String>, pub led: Vec<(String, String, String)> }
#[derive(Default)]
pub struct Library { pub words: BTreeSet<String>, pub uses: BTreeMap<String, usize>, pub outside: BTreeMap<String, String>, pub keywords: BTreeSet<String>, pub parts: BTreeMap<String, BTreeSet<String>>, pub coming: BTreeSet<String>, pub old: BTreeMap<String, String>, pub tongues: BTreeSet<String>, pub older: BTreeMap<String, (String, String)>, pub grown: BTreeMap<String, Vec<String>>, pub ways: BTreeMap<String, Vec<String>>, pub said: BTreeMap<String, Vec<(String, String)>>, pub kinds: BTreeMap<String, String>, pub waits: BTreeMap<String, String>, pub names: BTreeMap<String, String> }
impl Library {
    /// The words that the names of the files use although no page explains them yet, because their proposals still wait.
    /// An older text of a word explains it too. A folder that only holds the older texts of other words explains nothing itself.
    pub fn expect(&mut self, paths: &[&str]) {
        self.words.extend(paths.iter().filter_map(|p| p.strip_suffix("/AGENTS.md")).filter(|w| !w.contains('/')).map(String::from));
        let parts = sentences(paths.iter().copied());
        self.words.extend(parts.iter().map(|p| p.0.to_string()));
        for (_, path) in &parts { for word in path.split('/').filter(|w| !w.bytes().all(|c| c.is_ascii_digit()) && !self.names.contains_key(*w)) { if self.words.insert(word.into()) { self.coming.insert(word.into()); } } }
        self.tongues.extend(TONGUES.map(String::from));
    }
    /// Keeps what a sentence says about the past: the language and the sense of an older word, or the older words from which a word grew.
    /// `origins` has to run after the last sentence, because only then every older word is known.
    pub fn past(&mut self, word: &str, path: &str, text: &str) {
        let Some((role, _)) = path.split_once('/') else { return };
        if role == TYPE { let kind = &path[TYPE.len() + 1..]; self.kinds.insert(word.into(), self.names.get(kind).map_or(kind, |k| k).into()); if let Some(older) = older(text) { self.older.insert(word.into(), older); } } else { self.grown.entry(word.into()).or_default().push(path.into()) }
    }
    /// Only a language or a prefix as the role leads into the past, and only to a word that some older language really had.
    /// A calculus or a language for programs is a language too, but no word ever came from it in this way.
    /// English also joins words that are still alive, such as the log in blog.
    pub fn origins(&mut self) {
        self.words.extend(self.grown.keys().cloned());
        self.tongues.extend(TONGUES.map(String::from));
        let Library { older, grown, words, waits, .. } = self;
        for list in grown.values_mut() {
            let mut found: Vec<(bool, String)> = list.iter().filter_map(|p| p.split_once('/')).filter(|p| (p.0 == PREFIX || TONGUES.contains(&p.0)) && {
                if older.contains_key(p.1) || p.0 == LIVING && words.contains(p.1) { return true }
                // The page of this older word still waits, so the name of the file is all that a reader can know about it.
                waits.insert(p.1.into(), if p.0 == PREFIX { String::new() } else { p.0.into() }); true
            }).map(|p| (p.0 != PREFIX, p.1.to_string())).collect();
            found.sort(); *list = found.into_iter().map(|p| p.1).collect();
        }
        grown.retain(|_, list| !list.is_empty());
    }
    /// The forms of a word between its older word and today, one on each line of the file `way`: the language, the form, and its sense behind a colon.
    pub fn way(&mut self, word: &str, text: &str) {
        let form = |line: &str| { let (form, sense) = line.split_once(": ").map_or((line, ""), |p| p); let mut out = form.to_string(); if let Some(c) = out.get(..1).map(str::to_uppercase) { out.replace_range(..1, &c) } if !sense.is_empty() { out += &format!(" “{sense}”") } out };
        self.ways.insert(word.into(), text.lines().filter(|l| !l.is_empty()).map(form).collect());
    }
    pub fn add(&mut self, word: &str, block: &str) { if block == CODE || KINDS.contains(&block) { return } if self.parts.entry(word.into()).or_default().insert(block.into()) { *self.uses.entry(block.into()).or_default() += 1 } } }

/// The language of an older word and what it meant, as its first sentence says them: `Fligere is a Latin word for striking`.
pub fn older(text: &str) -> Option<(String, String)> {
    let (tongue, sense) = text.split_once(" is an ").or(text.split_once(" is a "))?.1.split_once(" word for ")?;
    tongue.starts_with(char::is_uppercase).then(|| (tongue.into(), sense.split(',').next().unwrap().into()))
}
/// Whether an older word stands somewhere behind another one.
fn leads(word: &str, old: &str, all: &Library, depth: usize) -> bool { depth < 9 && all.grown.get(word).is_some_and(|g| g.iter().any(|p| p == old || leads(p, old, all, depth + 1))) }
/// A word in a line of arrows. An older word has its language before it and its sense behind it, and a word whose page still waits has no link.
fn shown(word: &str, all: &Library) -> String {
    let tongue = |t: &str| title(t, None).0.split_at_checked(1).map_or(String::new(), |(a, b)| a.to_uppercase() + b).replace("Indoeuropean", "Indo-European");
    let link = |name: &str| if all.waits.contains_key(word) || all.coming.contains(word) || !all.words.contains(word) && !all.older.contains_key(word) { name.to_string() } else { format!("[{name}](/{word})") };
    match (all.older.get(word), all.waits.get(word)) {
        (Some((old, sense)), _) => format!("{} {} “{sense}”", tongue(old), link(word)),
        (None, Some(old)) => format!("{} {word}", tongue(old)).trim().into(),
        (None, None) => link(&title(word, all.outside.get(word)).0),
    }
}
/// The older words from which a word grew. A sentence can name a word and also the older word behind it, and then the younger one leads to both.
fn near(word: &str, all: &Library) -> Vec<String> { let near = all.grown.get(word).map_or(&[][..], |p| p); near.iter().filter(|p| !near.iter().any(|o| o != *p && leads(o, p, all, 0))).cloned().collect() }
/// The steps of a word down to its root, one on each line. If it grew from several words, the way of each one follows the way before it.
fn down(word: &str, all: &Library, depth: usize) -> Vec<String> {
    if depth > 9 { return vec![] }
    near(word, all).iter().enumerate().flat_map(|(i, old)| [format!("{}↓ {}", if i > 0 { "and " } else { "" }, shown(old, all))].into_iter().chain(down(old, all, depth + 1))).collect()
}
/// The kinds of a word from the nearest to the widest. The last ones explain each other, so the line stops before a word comes back.
fn kinds(word: &str, all: &Library) -> Vec<String> {
    let mut found: Vec<String> = vec![];
    let mut at = word;
    while let Some(kind) = all.kinds.get(at).filter(|k| *k != word && !found.contains(k)) { found.push(kind.clone()); at = kind }
    found
}
/// The tree of all words that grew from an older one, up to those that English uses today. Each line ends with the forms that a word had on its way.
fn tree(word: &str, all: &Library, depth: usize) -> String {
    let young = all.grown.iter().filter(|p| depth < 9 && p.1.iter().any(|o| o == word) && !p.1.iter().any(|o| o != word && leads(o, word, all, 0)));
    young.enumerate().map(|(i, (young, _))| {
        let way = all.ways.get(young).filter(|w| !w.is_empty()).map_or(String::new(), |w| format!(", by way of {}", w.join(", ")));
        let this = if all.older.contains_key(young) { shown(young, all) } else { format!("English {}", shown(young, all)) };
        format!("{}{}. {this}{way}\n{}", "   ".repeat(depth), i + 1, tree(young, all, depth + 1))
    }).collect()
}
/// Two older words show the same picture if they share one of their senses, such as `striking` in two languages.
fn alike(a: &str, b: &str) -> bool { let senses = |t: &str| -> BTreeSet<String> { t.split(" or ").flat_map(|p| p.split(" and ")).map(|p| p.trim_start_matches("a ").trim_start_matches("the ").to_string()).collect() }; !senses(a).is_disjoint(&senses(b)) }
/// One axis with two arrows, and a program draws both from the names of the files.
/// The root lies at the bottom, the word of today in the middle and the widest kind at the top. So `↓` always leads toward the root and `↑` always away from it, and each step has a line of its own, so the arrows really run up and down.
fn before(name: &str, all: &Library) -> String {
    let this = format!("**{}**", title(name, all.outside.get(name)).0);
    // An older word is always a word, so its kind tells nothing new.
    let kinds = if all.older.contains_key(name) { vec![] } else { kinds(name, all) };
    // A compound came from its two halves, and each of their pages leads further down.
    let two = halves(name, all).map(|(left, right)| format!("↓ {} + {}", shown(&left, all), shown(&right, all))).or(name.contains('/').then(|| format!("↓ {}", name.split('/').map(|p| shown(p, all)).collect::<Vec<_>>().join(" + "))));
    let column: Vec<String> = kinds.iter().rev().map(|k| format!("↑ {}", shown(k, all))).chain([this]).chain(down(name, all, 0)).chain(two).collect();
    if column.len() < 2 { String::new() } else { column.join(END) + GAP }
}
/// Behind the page stand everything that grew from the word and the words that are a kind of it. Neither gets an arrow, because this list runs down the page while time runs up.
fn behind(name: &str, all: &Library) -> String {
    let mut out = String::new();
    let mine = tree(name, all, 0);
    if !mine.is_empty() { out += &format!("\nEverything here that grew from it:\n\n{mine}") }
    if let Some((_, sense)) = all.older.get(name) {
        let same: Vec<String> = all.older.iter().filter(|o| o.0 != name && alike(sense, &o.1.1)).map(|(other, _)| shown(other, all)).collect();
        if !same.is_empty() { out += &format!("\nOther older words with the same picture:\n\n{}\n", count(&same)) }
    }
    let below: Vec<String> = all.kinds.iter().filter(|(w, k)| *k == name && !all.older.contains_key(*w)).map(|(w, _)| shown(w, all)).collect();
    let joined: Vec<String> = all.said.keys().filter(|s| s.contains('/') && (s.split('/').any(|w| w == name) || s.replace('/', "-") == name)).map(|s| format!("[{s}](/{s})")).collect();
    if let Some(said) = all.said.get(name) { out += &format!("\nWhere others use the word:\n\n{}\n", count(&said.iter().map(|(a, t)| example(a, t)).collect::<Vec<_>>())) }
    if !joined.is_empty() { out += &format!("\nWhere others use it together with another word: {}\n", joined.join(", ")) }
    let inside: Vec<String> = all.words.iter().filter(|w| w.strip_prefix(name).is_some_and(|rest| rest.starts_with('/'))).map(|w| shown(w, all)).collect();
    if !inside.is_empty() { out += &format!("\nWords that begin with **{}** as their widest part: {}\n", title(name, all.outside.get(name)).0, inside.join(", ")) }
    if !below.is_empty() { out += &format!("\nKinds of **{}**: {}\n", title(name, all.outside.get(name)).0, below.join(", ")) }
    out
}
/// A page as a reader sees it. The page of deprecations also lists every deprecated word with its reason, which stands on the page of that word.
pub fn write(name: &str, word: &Word, all: &Library) -> String {
    let list: Vec<String> = all.old.iter().filter(|_| name == OLD).map(|(old, why)| format!("{}: {why}.", shown(old, all))).collect();
    let text = before(name, all) + &page(word, all, false) + &behind(name, all);
    if list.is_empty() { text } else { text + "\n" + &count(&list) + "\n" }
}
/// The form in which somebody writes a page and `read` takes it: what plays the role has a capital letter there.
pub fn sketch(word: &Word, all: &Library) -> String { page(word, all, true) }
fn page(word: &Word, all: &Library, draft: bool) -> String {
    let pairs = pairs(word);
    let mut lines: Vec<String> = pairs.iter().map(|(role, text)| linked(role, text, all, draft)).collect();
    if let (Some((name, address)), Some(first)) = (word.thing.as_ref().and_then(|t| t.rsplit_once(' ')), lines.first_mut()) { *first = format!("[{name}]({address}){}", first.strip_prefix(name).map_or(format!(": {first}"), String::from)) }
    // Behind each sentence stand the passages of others that led to it. A draft leaves them out, because they are files of their own.
    if !draft { for (i, (line, (_, text))) in lines.iter_mut().zip(&pairs).enumerate() {
        for (n, (_, from, passage)) in word.led.iter().filter(|l| l.0 == text.to_lowercase()).enumerate() { *line += &format!("{}- [{}](https://{from}{}): {}", if i > 0 { "\n   " } else if n > 0 { "\n" } else { GAP }, source(from, all), fragment(passage), passage.lines().map(|l| format!("“{l}”")).collect::<Vec<_>>().join(" ")) }
    } }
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
    // A name from outside keeps the letters of its makers.
    if let Some(name) = passage(line).and_then(|p| named(p.1, all)).filter(|n| all.outside.contains_key(*n)) { return (name.clone(), line.into()) }
    if let Some(e) = entity(line, all).filter(|e| all.outside.contains_key(&e.2)) { return (e.2, line.into()) }
    let (at, name) = match (passage(line), entity(line, all)) { (Some(p), _) => (if p.0.is_empty() { 0 } else { p.0.len() + 1 }, term(p.1, all).cloned().unwrap_or("1".into())), (_, Some(e)) => (e.0, e.2), _ => return ("1".into(), line.into()) };
    (name, if at == 0 { line.into() } else { line[..at].to_string() + &line[at..at + 1].to_lowercase() + &line[at + 1..] })
}
/// The draft form of a stored sentence: the word that the file name gives gets its capital letter back.
fn draft(line: &str, role: &str, name: &str) -> String {
    let name = title(name, None).0;
    let part = |c: Option<char>| c.is_some_and(|c| c.is_alphanumeric() || c == '-' || c == '/');
    if line.to_lowercase().trim_start_matches('[').strip_prefix(&name).is_some_and(|rest| !part(rest.chars().next())) { return line.into() }
    let inside = passage(line).map_or(0..line.len(), |p| p.0.len() + 1..p.0.len() + 1 + p.1.len());
    let found = said(line, &name, usize::MAX..usize::MAX).into_iter().chain(line.match_indices(&name).map(|m| m.0)).find(|at| inside.contains(at) && (role != name || role == TYPE));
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
/// An address as the name of one file, and back. A name cannot hold a slash, so each sign that has a meaning in an address stands as its number, as in every address on the web: `/` is `%2F`.
pub fn name(address: &str) -> String { address.bytes().map(|b| if b.is_ascii_alphanumeric() || b"-._~".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect() }
/// The address that a file name says, if it says one. Each address has exactly one name, so two people who find the same example write the same file.
/// It begins with a domain, without `https://`, and has a slash behind it, because the domain alone is a place and no expression. It names the whole expression: a place inside of it, behind `#`, would give one expression many names.
pub fn address(file: &str) -> Option<String> {
    let mut parts = file.split('%');
    let mut out: Vec<u8> = parts.next()?.bytes().collect();
    for part in parts { out.push(u8::from_str_radix(part.get(..2)?, 16).ok()?); out.extend(part[2..].bytes()) }
    let found = String::from_utf8(out).ok()?;
    let domain = found.split('/').next()?;
    let good = |label: &str| !label.is_empty() && label.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-');
    (found.contains('/') && domain.contains('.') && domain.split('.').all(good) && found.bytes().all(|b| b.is_ascii_graphic() && b != b'#') && name(&found) == file).then_some(found)
}
/// Whether a file name begins like an address but names none, because it has a mistake in it or a place behind `#`. Without this question the page would leave the file out in silence.
pub fn lost(file: &str) -> bool { file.split_once("%2F").is_some_and(|(domain, _)| domain.contains('.') && domain.bytes().all(|b| b.is_ascii_alphanumeric() || b"-.".contains(&b))) && address(file).is_none() || file.split_once("%2F").is_some_and(|(player, from)| !player.contains('.') && lost(from)) }
/// The file of a passage that led to one sentence stands beside the file of this sentence. Its name is the name of that file, a slash as `%2F` and the address: `file/type/row%2Fexample.org%2Fa` belongs to `file/type/row`.
/// A folder could not have this name, because Git has the file there already. So all sources of a sentence stand behind it, and the end of the name finds everything that one source led to.
pub fn led(path: &str) -> Option<(String, String)> {
    let (folder, file) = path.rsplit_once('/').filter(|p| p.0.contains('/'))?;
    let (player, from) = file.split_once("%2F").filter(|p| !p.0.is_empty() && !p.0.contains(['.', '%']))?;
    address(from).map(|a| (format!("{folder}/{player}"), a))
}
/// The name under which a reader knows a source: the name of its own page here, the title of an article or else the address.
fn source(address: &str, all: &Library) -> String {
    let own = all.outside.iter().find_map(|(word, thing)| { let (name, at) = title(word, Some(thing)); (at.and_then(|a| a.strip_prefix("https://")) == Some(address)).then_some(name) });
    own.or(address.strip_prefix("en.wikipedia.org/wiki/").map(|t| t.replace('_', " "))).unwrap_or(address.into())
}
/// The end of an address that opens a page and marks each of these sentences there. Of a long one its first and last six words are enough.
pub fn fragment(passage: &str) -> String {
    let safe = |t: String| t.bytes().map(|b| if b.is_ascii_alphanumeric() || b"._~".contains(&b) { char::from(b).to_string() } else { format!("%{b:02X}") }).collect::<String>();
    let mark = |line: &str| { let w: Vec<&str> = line.split_whitespace().collect(); if w.len() > 12 { format!("text={},{}", safe(w[..6].join(" ")), safe(w[w.len() - 6..].join(" "))) } else { format!("text={}", safe(w.join(" "))) } };
    format!("#:~:{}", passage.lines().map(mark).collect::<Vec<_>>().join("&"))
}
/// What is wrong with such a file, if anything is. Each line is one whole sentence of the source, word for word and in its order there. Our own reading of it is our sentence, and the reason stands in the commit.
fn astray(path: &str, text: &str) -> Option<String> {
    let whole = |l: &str| l.starts_with(|c: char| !c.is_lowercase() && !c.is_whitespace()) && l.ends_with(['.', '?', '!', ':']);
    (text.trim().is_empty() || !text.trim_end().lines().all(whole)).then(|| format!("needs one whole sentence of the source on each line: {path}"))
}
/// The expressions of a commit: each word, or two joined words, with the addresses of the texts that others wrote about it.
/// The folders of the words stand side by side, so they are a set without an order. A folder inside another one joins two words in this order.
pub fn examples<'a>(paths: impl Iterator<Item = &'a str>) -> BTreeMap<String, Vec<String>> {
    let mut found: BTreeMap<String, Vec<String>> = BTreeMap::new();
    for path in paths { if let Some((words, file)) = path.rsplit_once('/').filter(|p| p.0.matches('/').count() < 2) { if let Some(address) = address(file) { found.entry(words.into()).or_default().push(address) } } }
    found
}
/// The two parts of such a file: what stands there word for word, and behind an empty line our reason why it belongs to the word.
fn parts(text: &str) -> Option<(&str, &str)> { text.trim_end().split_once("\n\n").filter(|p| !p.0.contains('\n') && !p.0.is_empty() && !p.1.trim().is_empty()) }
/// The line of a page for one expression. A reader sees its address without the root that every page here shares.
pub fn example(address: &str, text: &str) -> String { let (quote, why) = parts(text).unwrap_or((text, "")); format!("[{address}](https://{address}) says “{quote}”. {}", why.replace('\n', " ")) }
/// The exact check, as the search of a browser does it: the words that somebody wrote contain each word of the folder, letter by letter. Capital letters do not count, and a hyphen or an underscore counts as a space.
/// The entry of a dictionary has its word in its address, because its text explains the word without repeating it.
/// The check says only that the word is there. What it means there is the reason, and a reader decides about it.
pub fn holds(words: &str, address: &str, quote: &str) -> bool {
    let even = |text: &str| text.to_lowercase().replace(['-', '_'], " ");
    let entry = even(address.rsplit('/').next().unwrap().split("_(").next().unwrap());
    words.split('/').all(|word| even(quote).contains(&even(word)) || !words.contains('/') && entry == even(word))
}
/// What is wrong with the file of an expression, if anything is.
pub fn stray(words: &str, address: &str, text: &str) -> Option<String> {
    let Some((quote, _)) = parts(text) else { return Some(format!("needs a line that somebody wrote, an empty line and our reason: {words}/{}", name(address))) };
    if quote.split_whitespace().count() > 25 { return Some(format!("quotes more than 25 words: {words}/{}", name(address))) }
    (!holds(words, address, quote)).then(|| format!("does not hold the words of its folder letter by letter: {words}/{}", name(address)))
}
/// The page of two joined words: what each of them means here, and everybody who uses them together.
pub fn said_by(words: &str, said: &[(String, String)], meanings: &[String]) -> String { format!("{words}\n\n{}\n\nWhere others use both words:\n\n{}\n", meanings.join(END), count(&said.iter().map(|(a, t)| example(a, t)).collect::<Vec<_>>())) }
/// The files of a commit that hold a sentence, each with its word and the path inside of it. A word whose type is not there yet has only older texts.
pub fn sentences<'a>(paths: impl Iterator<Item = &'a str> + Clone) -> Vec<(&'a str, &'a str)> {
    let number = |name: &str| !name.is_empty() && name.bytes().all(|c| c.is_ascii_digit());
    let old: BTreeSet<&str> = paths.clone().filter_map(|p| p.strip_suffix("/1")).filter(|w| !w.contains('/')).collect();
    let deep = deep(paths.clone());
    let new: BTreeSet<&str> = paths.clone().filter_map(|p| cut(p, &deep)).filter(|p| !old.contains(p.0) && p.1.strip_prefix("type/").is_some_and(|n| !n.contains(['/', '.']) && !number(n))).map(|p| p.0).collect();
    let mut found: Vec<_> = paths.filter_map(|p| cut(p, &deep)).filter(|(word, path)| {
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

/// The key by which everybody recognizes GitHub. It looks like a password and is none.
const GITHUB: &str = "AAAAC3NzaC1lZDI1NTE5AAAAIOMqqnkVzrm0SdG6UOoqKLsabgH5C9okWi0dh2l9GKJl";
/// What no stranger may see, if the text holds any of it: a folder of a computer, the mail address of a person, a key, a password or a character that nobody sees.
/// A sign alone, as in this line of code, is none.
pub fn hidden(text: &str) -> Option<&'static str> {
    let sign = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
    // Such characters can carry a second text inside of the first, and a reader of the proposal would not notice it.
    if text.chars().any(|c| matches!(c as u32, 0xad | 0x115f | 0x1160 | 0x180e | 0x200b..=0x200f | 0x202a..=0x202e | 0x2060..=0x206f | 0x3164 | 0xe000..=0xf8ff | 0xfe00..=0xfe0f | 0xfeff | 0xfff0..=0xfffb | 0xe0000..=0x10ffff)) { return Some("a character that nobody sees") }
    if text.contains(concat!("-----", "BEGIN ")) { return Some("a key") }
    for word in text.split_whitespace() {
        let follows = |place: &str| word.match_indices(place).any(|(at, _)| !sign(word[..at].chars().next_back()) && sign(word[at + place.len()..].chars().next()));
        if ["/Users/", "/home/", "/var/folders/", "/private/tmp/", "/private/var/"].iter().any(|p| follows(p)) { return Some("a folder of a computer") }
        // An address at github.com is the way to a repository, and no person gets mail there.
        if word.match_indices('@').any(|(at, _)| sign(word[..at].chars().next_back()) && sign(word[at + 1..].chars().next()) && !word[at + 1..].starts_with("github.com") && word[at + 1..].split_once('.').is_some_and(|(_, end)| sign(end.chars().next()))) { return Some("a mail address") }
        // Each of these beginnings belongs to the passwords of one service.
        let long = |start: &str| word.match_indices(start).any(|(at, _)| !sign(word[..at].chars().next_back()) && word[at + start.len()..].bytes().take_while(|c| c.is_ascii_alphanumeric() || b"-_".contains(c)).count() >= 16);
        if ["ghp_", "gho_", "ghu_", "ghs_", "ghr_", "github_pat_", "glpat-", "sk-", "xoxb-", "xoxp-", "AKIA", "ASIA", "AIza", "npm_", "hf_", "tskey-"].iter().any(|s| long(s)) { return Some("a password") }
        // Any other password is a long row of small letters, capitals and digits. A hash has no capitals.
        if word.split(|c: char| !c.is_ascii_alphanumeric()).any(|w| w.len() >= 28 && w != GITHUB && [u8::is_ascii_lowercase, u8::is_ascii_uppercase, u8::is_ascii_digit].iter().all(|kind| w.bytes().any(|c| kind(&c)))) { return Some("a password") }
    }
    None
}
/// Which file holds the words that never leave, one on each line. It lies in a folder that never leaves itself.
pub const NEVER: &str = "publication/.why/never.txt";
/// A link to a proposal leads strangers nowhere, because only the principal can open it. So its word stays, and its address goes.
pub fn unlinked(text: &str) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(at) = rest.find("](https://github.com/") {
        let end = rest[at..].find(')').map_or(rest.len(), |e| at + e);
        let proposal = rest[at..end].rsplit_once("/pull/").is_some_and(|(_, n)| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit()));
        match rest[..at].rfind('[').filter(|_| proposal && end < rest.len()) {
            Some(open) => { out += &rest[..open]; out += &rest[open + 1..at]; rest = &rest[end + 1..] }
            None => { out += &rest[..at + 2]; rest = &rest[at + 2..] }
        }
    }
    out + rest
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

/// The file with the reasons of a word and everything behind it. It is for the principal alone.
pub const WHY: &str = ".why";
/// The line in a description. Above it stands the page, and below it what stays private.
pub const LINE: &str = "\n---\n";
/// The heading before the code in the private part. It is made from what is public, so its lines may stand in published files too.
pub const CODED: &str = "## What the text compiles to";
/// The heading before the pages of all words in a stack. The proposal at the top shows them, so that one reading is enough.
pub const WHOLE: &str = "## The whole stack";
/// The heading before the sentences that come and go. They are public themselves, or they were.
pub const CHANGED: &str = "## What changes in the public text";
/// Whether a name can stand in an address as it is: letters, digits and `-._~`, and everything else as two digits behind a percent sign.
fn portable(name: &str) -> bool {
    let b = name.as_bytes();
    !name.is_empty() && !name.starts_with('.') && (0..b.len()).all(|i| b[i].is_ascii_alphanumeric() || b"-._~".contains(&b[i]) || b[i] == b'%' && b.len() > i + 2 && b[i + 1..i + 3].iter().all(u8::is_ascii_hexdigit))
}
/// Every kind of file that may go to strangers, and how many bytes it has at most. Nothing leaves by itself: each form of a path stands in this list, and every other one stops the publication.
/// Six kinds of folders hold them: the top, the workflow, a word, a role of a word, two joined words, and the code of a word.
pub fn form(path: &str) -> Option<(&'static str, usize)> {
    if path == "LICENSE.txt" { return Some(("license", 10_000)) }
    if [".github/workflows/AGENTS.md", ".github/workflows/publish.yml"].contains(&path) { return Some(("workflow", 20_000)) }
    let parts: Vec<&str> = path.split('/').collect();
    if path.len() > 400 || !parts.iter().all(|p| p.len() <= 255 && portable(p)) { return None }
    let name = parts[parts.len() - 1];
    let bare = |n: &str| n.bytes().all(|c| c.is_ascii_alphanumeric() || b"-_".contains(&c));
    let number = |n: &str| n.bytes().all(|c| c.is_ascii_digit());
    let program = |n: &str| n == "Cargo.lock" || n.rsplit_once('.').is_some_and(|(n, kind)| bare(n) && ["rs", "wgsl", "html", "toml"].contains(&kind));
    match parts[..] {
        ["AGENTS.md" | "README.md"] => Some(("page", 200_000)),
        // An expression has its address as its name. It stands in the folder of a word, or of two joined words.
        [word, _] | [word, _, _] if address(name).is_some() => (bare(word) && (parts.len() == 2 || bare(parts[1]))).then_some(("passage", 2_000)),
        // The passage that led to one sentence stands beside it.
        [..] if led(path).is_some_and(|l| l.0.split('/').all(bare)) => Some(("passage", 2_000)),
        [word, _] if !bare(word) => None,
        // The name of something from outside or an older sentence, the way of a word, its page, or a program.
        [_, file] if number(file) => Some(("name", 600)),
        [_, WAY] => Some(("way", 2_000)),
        [_, "AGENTS.md" | "README.md"] => Some(("page", 200_000)),
        [_, file] if program(file) => Some(("program", 200_000)),
        [word, other, "AGENTS.md" | "README.md"] if bare(word) && bare(other) => Some(("page", 200_000)),
        [word, CODE, player] if bare(word) && number(player) => Some(("code", 10_000)),
        // A sentence joins the word with a role and with what plays it.
        [_, _, _] if parts.iter().all(|n| bare(n)) => Some(("sentence", 600)),
        // The same inside of other folders, for a word whose name has several parts, and its page.
        [.., "AGENTS.md" | "README.md"] if parts.len() < 9 && parts[..parts.len() - 1].iter().all(|n| bare(n)) => Some(("page", 200_000)),
        [_, _, _, _, ..] if parts.len() < 10 && parts.iter().all(|n| bare(n)) => Some((if number(name) { "name" } else { "sentence" }, 600)),
        _ => None,
    }
}
/// `Some(false)` is the folder `.why`, or the file of this name in older words. Whatever lies there stays with the principal, reasons and programs alike.
/// `None` means that the path has none of the forms above. Then nothing at all leaves until somebody has decided.
pub fn open(path: &str) -> Option<bool> {
    if path.split('/').any(|p| p == WHY) { return Some(false) }
    form(path).map(|_| true)
}
/// What is wrong with the text of a file that may leave, if anything is. Every text is a row of ordinary characters, and a sentence is one line of at most 25 words.
pub fn unfit(path: &str, text: &str) -> Option<String> {
    if let Some((kind, most)) = form(path) && text.len() > most { return Some(format!("is longer than a {kind} may be: {path}")) }
    if text.trim().is_empty() || text.chars().any(|c| c == '\u{fffd}' || c.is_control() && c != '\n' && c != '\t') { return Some(format!("is no plain text: {path}")) }
    let parts: Vec<&str> = path.split('/').collect();
    let sentence = parts.len() > 2 && parts[1] != CODE && address(parts[2]).is_none() && led(path).is_none() && !path.starts_with('.');
    // A link inside an older sentence brings its address with it, and nobody reads that as words.
    let words = passage(text.trim()).map_or(text.trim().to_string(), |(before, name, _, rest)| format!("{before}{name}{rest}"));
    (sentence && (text.trim_end().contains('\n') || words.split_whitespace().count() > 25)).then(|| format!("is no sentence of one line: {path}"))
}
/// The private lines of a commit: every line of prose under the name `.why`, and what the message of a merge says below its line. No published file may repeat one.
/// A private program may share a line with a public one, because the same step often has the same code.
fn private(commit: &str, files: &[(String, String, String)]) -> BTreeSet<String> {
    let why = contents(&files.iter().filter(|f| open(&f.2) == Some(false) && f.2.rsplit('/').next().is_some_and(|n| n == WHY || !n.contains('.') || n.ends_with(".md"))).map(|f| f.1.clone()).collect::<Vec<_>>());
    let log = String::from_utf8_lossy(&git(&["log", "--format=%B%x00", commit], b"")).into_owned();
    // Three sections repeat what is public, and only a quotation in them is private. A merge breaks long lines, so a quotation goes on until the next empty line.
    let own = |text: &str| { let (mut made, mut quoted) = (false, false); text.lines().filter(|l| { if l.starts_with("## ") { made = [CODED, WHOLE, CHANGED].contains(&l.trim()) } quoted = l.starts_with("> ") || quoted && !l.trim().is_empty(); !made || quoted }).map(String::from).collect::<Vec<_>>() };
    why.iter().map(String::as_str).chain(log.split('\0').filter_map(|m| m.split_once(LINE)).map(|m| m.1)).flat_map(own).collect::<Vec<_>>().iter().map(|l| l.trim_start_matches("> ").trim()).filter(|l| l.len() > 60).map(String::from).collect()
}

/// How many files one publication may bring, and how many bytes they may have together.
const MOST: usize = 3_000;
const HEAVY: usize = 8_000_000;
/// The files of a commit: the mode, the hash and the path of each.
fn list(commit: &str) -> BTreeSet<(String, String, String)> {
    String::from_utf8(git(&["ls-tree", "-r", "-z", commit], b"")).unwrap().split('\0').filter_map(|l| l.split_once('\t')).map(|(about, path)| { let mut a = about.split(' '); (a.next().unwrap().into(), a.nth(1).unwrap().into(), path.into()) }).collect()
}
/// The last look, at what the next step really sends. It believes nothing that was found before, and reads each commit, each file and each message again that strangers do not have yet.
pub fn look(copy: &str, new: &str, secret: &BTreeSet<String>, never: &[String]) -> Result<(), String> {
    let made: Vec<String> = String::from_utf8(git(&["rev-list", new, &format!("^{copy}")], b"")).unwrap().lines().map(String::from).collect();
    if made.len() != 2 { return Err(format!("{} commits would leave, and it has to be one with the sentences and one with the pages", made.len())) }
    let had: BTreeSet<_> = list(copy).into_iter().chain(list(&format!("{copy}^2"))).collect();
    let paths: BTreeSet<&String> = had.iter().map(|f| &f.2).collect();
    let telling = |text: &str| { let low = text.to_lowercase(); hidden(text).or(never.iter().any(|n| low.contains(n.as_str())).then_some("a word that never leaves")).or(secret.iter().any(|s| text.contains(s.as_str())).then_some("a private line")) };
    let mut heavy = 0;
    for commit in &made {
        let raw = String::from_utf8(git(&["cat-file", "-p", commit], b"")).map_err(|_| "this message is no plain text")?;
        let (head, message) = raw.split_once("\n\n").unwrap_or((&raw, ""));
        for line in head.lines() {
            let (kind, value) = line.split_once(' ').unwrap_or((line, ""));
            let mail = value.split_once('<').and_then(|v| v.1.split_once('>')).map_or("", |v| v.0);
            if !["tree", "parent", "author", "committer"].contains(&kind) || mail.contains('@') && !mail.ends_with("@users.noreply.github.com") { return Err(format!("would leave with {commit}: {kind}")) }
        }
        if let Some(what) = telling(message) { return Err(format!("the message of {commit} holds {what}")) }
        if message.lines().any(|l| l == "---") { return Err(format!("the message of {commit} has a private part")) }
        let files: Vec<_> = list(commit).into_iter().filter(|f| !had.contains(f)).collect();
        for ((mode, _, path), text) in files.iter().zip(contents(&files.iter().map(|f| f.1.clone()).collect::<Vec<_>>())) {
            let link = mode == "120000" && path.ends_with("/README.md") && text == "AGENTS.md";
            if open(path) != Some(true) && !(paths.contains(path) && open(path).is_none()) { return Err(format!("would leave with {commit}: {path}")) }
            if mode != "100644" && !link { return Err(format!("is no ordinary file: {path}")) }
            if form(path).is_some_and(|f| text.len() > f.1) { return Err(format!("is too long: {path}")) }
            if let Some(what) = telling(path).or(telling(&text)).or(address(path.rsplit('/').next().unwrap()).and_then(|a| telling(&a))) { return Err(format!("holds {what}: {path}")) }
            heavy += text.len();
        }
    }
    if heavy > HEAVY { return Err(format!("{heavy} bytes are more than one publication may have")) }
    Ok(())
}
/// page make <commit> <branch> <message> [<commit to stand on>]
pub fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    match make(&args) { Ok(done) => println!("{done}"), Err(problem) => { eprintln!("{problem}"); exit(1) } }
}
/// Writes the commits for strangers into the repository of this folder. It sends nothing: the next step of the workflow does that, and only if this one succeeds.
pub fn make(args: &[String]) -> Result<String, String> {
    let list = String::from_utf8(git(&["-c", "core.quotepath=off", "ls-tree", "-r", &args[1]], b"")).unwrap();
    let files: Vec<(String, String, String)> = list.lines().map(|l| { let (about, path) = l.split_once('\t').unwrap(); let mut a = about.split(' '); (a.next().unwrap().into(), a.nth(1).unwrap().into(), path.into()) }).collect();
    let mut gone: BTreeSet<String> = BTreeSet::new();
    let mut new: Vec<(String, String, String)> = vec![];
    // What lies in the folder `.why` is no part of a page, whatever its name looks like.
    let blobs: BTreeMap<&str, &str> = files.iter().filter(|f| open(&f.2) != Some(false)).map(|f| (f.2.as_str(), f.1.as_str())).collect();
    let parts = sentences(blobs.keys().copied());
    let paths: Vec<String> = parts.iter().map(|(word, path)| format!("{word}/{path}")).collect();
    let mut words: BTreeMap<String, Word> = BTreeMap::new();
    let texts = contents(&paths.iter().map(|p| blobs[p.as_str()].to_string()).collect::<Vec<_>>());
    for ((word, path), text) in parts.iter().zip(&texts) { place(words.entry(word.to_string()).or_default(), path, text.trim_end().into()) }
    let from: Vec<(&str, String, String)> = blobs.keys().filter_map(|p| led(p).map(|(sentence, address)| (*p, sentence, address))).collect();
    for ((path, sentence, address), text) in from.iter().zip(contents(&from.iter().map(|f| blobs[f.0].to_string()).collect::<Vec<_>>())) {
        let Some(at) = paths.iter().position(|p| p == sentence) else { return Err(format!("there is no sentence to which this passage could have led: {path}")) };
        if let Some(problem) = astray(path, &text) { return Err(problem) }
        words.get_mut(parts[at].0).unwrap().led.push((texts[at].trim_end().to_lowercase(), address.clone(), text.trim_end().to_string()));
    }
    gone.extend(from.iter().map(|f| f.0.to_string()));
    gone.extend(paths);
    if let Some(lost) = blobs.keys().find(|p| p.rsplit('/').next().is_some_and(lost)) { return Err(format!("this name is no whole address, so nobody would see the file: {lost}")) }
    let examples = examples(blobs.keys().copied());
    // Every word of a folder has to be a word of its own before others can stand under it.
    let known = |word: &str| words.get(word).is_some_and(|w| !w.meaning.is_empty());
    if let Some(alone) = examples.keys().find(|s| !s.split('/').all(known)) { return Err(format!("each word needs a page of its own first: {alone}")) }
    let mut said: BTreeMap<String, Vec<(String, String)>> = BTreeMap::new();
    for (words, found) in &examples {
        let texts = contents(&found.iter().map(|a| blobs[format!("{words}/{}", name(a)).as_str()].to_string()).collect::<Vec<_>>());
        if let Some(problem) = found.iter().zip(&texts).find_map(|(a, t)| stray(words, a, t)) { return Err(problem) }
        gone.extend(found.iter().map(|a| format!("{words}/{}", name(a))));
        said.insert(words.clone(), found.iter().cloned().zip(texts).collect());
    }
    let mut all = Library::default();
    for (folder, word) in words.iter().filter(|w| w.0.contains('/')) { let name = title(folder, word.thing.as_ref()).0; if let Some(other) = all.names.insert(name.replace(' ', "-"), folder.clone()) { return Err(format!("two words have the name {name}: {other} {folder}")) } }
    for (folder, word) in &words { all.words.insert(folder.clone()); if let Some(thing) = &word.thing { all.outside.insert(folder.clone(), thing.clone()); } if keyword(&word.code) { all.keywords.insert(folder.clone()); } for block in word.blocks.keys() { all.add(folder, block) } }
    for (folder, path) in &parts { if path.split_once('/').is_some_and(|p| p.0 == OLD) { let why = words[*folder].blocks[OLD].join(". "); let (_, why) = stored(&why, &all); all.old.insert(folder.to_string(), why); } }
    all.tongues = parts.iter().filter(|p| p.1 == TONGUE).map(|p| p.0.to_string()).collect();
    for ((word, path), text) in parts.iter().zip(&texts) { all.past(word, path, text.trim_end()) }
    all.origins();
    let ways: Vec<(&str, &str)> = blobs.iter().filter_map(|(path, blob)| path.split_once('/').filter(|p| p.1 == WAY).map(|p| (p.0, *blob))).collect();
    for ((word, _), text) in ways.iter().zip(contents(&ways.iter().map(|w| w.1.to_string()).collect::<Vec<_>>())) { all.way(word, &text) }
    all.expect(&blobs.keys().copied().collect::<Vec<_>>());
    all.said = said;
    for (folder, word) in &words {
        let kind = parts.iter().filter(|p| p.0 == folder).find_map(|p| p.1.strip_prefix("type/"));
        if word.thing.is_none() && kind.is_some() && !single(folder, kind, &all) { return Err(format!("a compound needs a page for each half, and its last half has to be its kind: {folder}")) }
        if word.thing.as_ref().map_or(folder.contains('_'), |t| !outside(folder, t)) { return Err(format!("the folder of something from outside is its name with an underscore for each space: {folder}")) }
    }
    tell(&args[1], words.values_mut(), &all);
    for (folder, word) in &words {
        new.push(("100644".into(), format!("{folder}/AGENTS.md"), write(folder, word, &all)));
        new.push(("120000".into(), format!("{folder}/README.md"), "AGENTS.md".into()));
    }
    for (words_here, said) in all.said.iter().filter(|s| s.0.contains('/')) {
        let meanings: Vec<String> = words_here.split('/').map(|w| linked(TYPE, &words[w].meaning.join(" "), &all, false)).zip(words_here.split('/')).map(|(line, w)| format!("[{w}](/{w}): {line}")).collect();
        new.push(("100644".into(), format!("{words_here}/AGENTS.md"), said_by(words_here, said, &meanings)));
        new.push(("120000".into(), format!("{words_here}/README.md"), "AGENTS.md".into()));
    }
    // The first page explains the name above it. Both files are the same blob, because a profile may not follow a link between files.
    for name in words.get(FIRST).map_or(vec![], |_| vec!["AGENTS.md", "README.md"]) { new.push(("100644".into(), name.into(), write(FIRST, &words[FIRST], &all))) }
    // Every file passes here on its way to strangers, whoever has proposed it. One hidden thing stops the whole publication.
    // Older texts have names of many kinds. One that strangers already have under the same name may stay.
    let known: BTreeMap<String, String> = args.get(4).map(|copy| String::from_utf8(git(&["ls-tree", "-r", "-z", &format!("{copy}^2")], b"")).unwrap().split('\0').filter_map(|l| l.split_once('\t')).map(|(about, path)| (path.into(), about.rsplit(' ').next().unwrap().into())).collect()).unwrap_or_default();
    let may = |path: &str| open(path).or(known.contains_key(path).then_some(true));
    let strange: Vec<&str> = files.iter().filter(|f| args.len() > 4 && may(&f.2).is_none()).map(|f| f.2.as_str()).collect();
    if !strange.is_empty() { return Err(format!("nobody has said whether these may be published: {}", strange.join(" "))) }
    // Each file that strangers do not have yet has to be an ordinary one, in the folder of a word that has a first sentence. A program makes the pages, so nobody writes one by hand.
    let fresh: Vec<_> = files.iter().filter(|f| args.len() > 4 && may(&f.2) == Some(true) && known.get(&f.2) != Some(&f.1)).collect();
    let tops: BTreeSet<&str> = known.keys().map(|p| p.split('/').next().unwrap()).collect();
    for (mode, _, path) in fresh.iter().map(|f| (f.0.as_str(), &f.1, f.2.as_str())) {
        let top = path.split('/').next().unwrap();
        if mode != "100644" { return Err(format!("is no ordinary file: {path}")) }
        if path.contains('/') && !tops.contains(top) && !words.get(top).is_some_and(|w| !w.meaning.is_empty() || w.thing.is_some()) { return Err(format!("this folder is no word, because it has no first sentence: {path}")) }
        if path.matches('/').count() > 2 && !gone.contains(path) && !known.contains_key(path) { return Err(format!("this folder is no word, because it has no first sentence: {path}")) }
        if form(path).is_some_and(|f| f.0 == "page") && !known.contains_key(path) { return Err(format!("a program makes this page, so nobody writes it by hand: {path}")) }
    }
    if fresh.len() > MOST { return Err(format!("{} new files are more than one publication may have", fresh.len())) }
    // Some computers do not tell capitals from small letters. There one of two such files would hide the other one.
    let mut same: BTreeMap<String, &str> = BTreeMap::new();
    for path in files.iter().map(|f| f.2.as_str()).filter(|p| args.len() > 4 && may(p) == Some(true)) {
        for place in path.match_indices('/').map(|(at, _)| &path[..at]).chain([path]) { if let Some(other) = same.insert(place.to_lowercase(), place).filter(|o| *o != place) { return Err(format!("{other} and {place} differ only in capitals")) } }
    }
    if let Some(problem) = fresh.iter().zip(contents(&fresh.iter().map(|f| f.1.clone()).collect::<Vec<_>>())).find_map(|(f, text)| unfit(&f.2, &text)) { return Err(problem) }
    let secret = private(&args[1], &files);
    let never: Vec<String> = match files.iter().find(|f| f.2 == NEVER) {
        Some(list) => contents(&[list.1.clone()])[0].lines().map(|l| l.trim().to_lowercase()).filter(|l| !l.is_empty()).collect(),
        None if args.len() > 4 => return Err(format!("the list of what never leaves is missing: {NEVER}")),
        None => vec![],
    };
    let files: Vec<_> = files.into_iter().filter(|f| may(&f.2) != Some(false)).collect();
    let shown: Vec<_> = files.iter().filter(|f| !f.2.starts_with(".github/")).collect();
    let bad: Vec<String> = shown.iter().zip(contents(&shown.iter().map(|f| f.1.clone()).collect::<Vec<_>>())).filter_map(|(f, text)| hidden(&text).or(hidden(&f.2)).map(|what| format!("{} holds {what}", f.2))).collect();
    let told: Vec<&str> = new.iter().map(|n| (n.1.as_str(), n.2.clone())).chain(shown.iter().map(|f| f.2.as_str()).zip(contents(&shown.iter().map(|f| f.1.clone()).collect::<Vec<_>>()))).filter(|(_, text)| secret.iter().any(|s| text.contains(s.as_str()))).map(|p| p.0).collect();
    if !told.is_empty() { return Err(format!("holds a private line: {}", told.join(" "))) }
    if !bad.is_empty() { return Err(format!("not for strangers: {}", bad.join(" "))) }
    let mut stream: Vec<u8> = vec![];
    for (i, (_, _, text)) in new.iter().enumerate() { stream.extend(format!("blob\nmark :{}\ndata {}\n{text}\n", i + 1, text.len()).bytes()) }
    let who = String::from_utf8(git(&["var", "GIT_COMMITTER_IDENT"], b"")).unwrap();
    let commit = |name: &str, mark: usize, message: &str| format!("commit {name}\nmark :{mark}\ncommitter {}\ndata {}\n{message}\n", who.trim(), message.len()).into_bytes();
    // The accepted commit itself never leaves, because its message has a private part. Strangers get the sentences as a commit of their own, which stands behind the pages.
    if let Some(copy) = args.get(4) {
        let message = String::from_utf8_lossy(&git(&["log", "-1", "--format=%B", &args[1]], b"")).replace('\r', "");
        stream.extend(commit("refs/sentences", new.len() + 1, &unlinked(message.split(LINE).next().unwrap().trim())));
        stream.extend(format!("from {copy}^2\ndeleteall\n").bytes());
        for (mode, hash, path) in &files { stream.extend(format!("M {mode} {hash} {path}\n").bytes()) }
        stream.push(b'\n');
    }
    stream.extend(commit(&args[2], new.len() + 2, &args[3]));
    stream.extend(match args.get(4) { Some(copy) => format!("from {copy}\nmerge :{}\n", new.len() + 1), None => format!("from {}\n", args[1]) }.bytes());
    stream.extend(b"deleteall\n");
    for (mode, hash, path) in files.iter().filter(|f| !gone.contains(&f.2)) { stream.extend(format!("M {mode} {hash} {path}\n").bytes()) }
    for (i, (mode, path, _)) in new.iter().enumerate() { stream.extend(format!("M {mode} :{} {path}\n", i + 1).bytes()) }
    stream.push(b'\n');
    git(&["-c", "core.ignorecase=false", "fast-import", "--quiet", "--force"], &stream);
    if let Some(copy) = args.get(4) { look(copy, &args[2], &secret, &never)? }
    Ok(format!("{} files written, {} removed", new.len(), gone.len()))
}

/// The workflow runs these tests before each publication, and one failure stops it. `rustc --test page/main.rs` runs them anywhere.
#[cfg(test)]
mod tests {
    use super::*;
    const SECRET: &str = "This private line is long enough for the guard to find it again in every file and in every message.";
    fn run(args: &[&str], input: &str) -> String { String::from_utf8(git(args, input.as_bytes())).unwrap().trim().into() }
    /// A commit with these files, on top of another one.
    fn state(files: &[(&str, &str)], message: &str, parent: &str) -> String {
        let mut stream = format!("commit refs/heads/draft\nmark :1\ncommitter {}\ndata {}\n{message}\n", run(&["var", "GIT_COMMITTER_IDENT"], ""), message.len());
        if !parent.is_empty() { stream += &format!("from {parent}\n") }
        stream += "deleteall\n";
        for (path, text) in files.iter().chain([&(NEVER, "Hidden Street\n")].into_iter().filter(|_| message != "without the list")) { let (mode, path) = path.split_once(' ').unwrap_or(("100644", path)); stream += &format!("M {mode} inline {path}\ndata {}\n{text}\n", text.len()) }
        run(&["-c", "core.ignorecase=false", "fast-import", "--quiet", "--force"], &(stream + "\n"));
        run(&["rev-parse", "refs/heads/draft"], "")
    }
    fn publish(commit: &str) -> Result<String, String> { make(&["make", commit, "refs/heads/main", "file (#2)", "copy"].map(String::from)) }

    #[test]
    fn a_compound_joins_two_words_and_ends_with_its_kind() {
        let all = library(&[("file/type/row", "A file is a row"), ("row/type/group", "A row is a group"), ("file-row/type/row", "A file-row is a row"), ("page/type/file-row", "A page is a file-row")]);
        assert!(single("file", Some("row"), &all));
        assert!(APPROVED.iter().all(|name| single(name, None, &all)));
        assert!(single("file-row", Some("row"), &all));
        assert!(!single("file-row", Some("group"), &all), "its kind is not its last half");
        assert!(before("file-row", &all).ends_with("**file-row**  \n↓ [file](/file) + [row](/row)\n\n"), "{}", before("file-row", &all));
        assert!(!single("file-group", Some("group"), &all), "the group has no page here");
        assert!(single("page-file-row", Some("file-row"), &all), "a half can be a compound");
        assert_eq!(entity("A page is a File-row", &all).map(|e| e.2), Some("file-row".into()));
        for (folder, thing, good) in [("David_Hume", "David Hume https://a.org/", true), ("david-hume", "David Hume https://a.org/", true), ("Git", "Git https://a.org/", true), ("david_hume", "David Hume https://a.org/", false), ("Hume", "David Hume https://a.org/", false)] { assert_eq!(outside(folder, thing), good, "{folder}") }
    }

    #[test]
    fn a_word_and_two_joined_words_show_who_uses_them() {
        let paths = ["file/type/row", "file/example.org%2Ffile", "row/type/group", "file/row/example.org%2Fa", "file/row/example.org", "page/main.rs", "file/row/group/example.org%2Fa"];
        assert_eq!(examples(paths.into_iter()).into_iter().collect::<Vec<_>>(), [("file".to_string(), vec!["example.org/file".to_string()]), ("file/row".to_string(), vec!["example.org/a".to_string()])]);
        assert_eq!(sentences(paths.into_iter()), [("file", "type/row"), ("row", "type/group")]);
        let mut all = library(&[("file/type/row", "A file is a row"), ("row/type/group", "A row is a group")]);
        let said = vec![("example.org/a".to_string(), "A file is one row.\n\nIt says so.\n".to_string())];
        all.said.insert("file/row".into(), said.clone()); all.said.insert("file".into(), said.clone());
        for page in ["file", "row", "file-row"] { assert!(behind(page, &all).contains("together with another word: [file/row](/file/row)"), "{page}") }
        assert!(behind("file", &all).contains("Where others use the word:\n\n1. [example.org/a](https://example.org/a) says “A file is one row.”. It says so."), "{}", behind("file", &all));
        assert_eq!(said_by("file/row", &said, &["one".into(), "two".into()]), "file/row\n\none  \ntwo\n\nWhere others use both words:\n\n1. [example.org/a](https://example.org/a) says “A file is one row.”. It says so.\n");
    }

    #[test]
    fn an_expression_holds_the_words_of_its_folder() {
        for (words, address, quote, good) in [("file", "a.org/x", "Many Files here", true), ("file", "a.org/x", "a row of papers", false), ("file", "a.org/word/file", "a row of papers", true), ("file", "a.org/wiki/File_(computing)", "a row", true), ("file", "a.org/profile", "a row", false), ("file/row", "a.org/file", "one row", false), ("file/row", "a.org/x", "each row is a file", true), ("file-row", "a.org/x", "a file row", true), ("file-row", "a.org/x", "a row of a file", false)] { assert_eq!(holds(words, address, quote), good, "{words} {address} {quote}") }
        assert_eq!(stray("file", "a.org/x", "One file.\n\nWhy it belongs here."), None);
        for (text, problem) in [("", "needs a line"), ("One file.", "needs a line"), ("One\nfile.\n\nWhy.", "needs a line"), ("One row.\n\nWhy.", "letter by letter")] { assert!(stray("file", "a.org/x", text).unwrap().contains(problem), "{text}") }
        assert!(stray("file", "a.org/x", &("file ".repeat(26) + "\n\nWhy.")).unwrap().contains("25"));
    }

    #[test]
    fn each_address_has_one_name_without_a_slash() {
        for (text, file) in [("example.org/a/b", "example.org%2Fa%2Fb"), ("example.org/watch?v=aB_1&t=3", "example.org%2Fwatch%3Fv%3DaB_1%26t%3D3"), ("example.org/a%20b", "example.org%2Fa%2520b")] {
            assert_eq!(name(text), file);
            assert_eq!(address(file).as_deref(), Some(text));
        }
        // No second name for one address, no place inside of it, no protocol, and no word that is not a domain.
        for file in ["example.org%2fa", "%65xample.org", "example.org%2Fa%23b", "https%3A%2F%2Fexample.org", "0", "AGENTS.md%2Fa", "a%2", "example..org", "example.org"] { assert_eq!(address(file), None, "{file}") }
    }

    #[test]
    fn a_file_with_a_wrong_address_is_never_left_out_in_silence() {
        for file in ["example.org%2Fa%23b", "example.org%2Fa%2fb", "Example.org%2Fa"] { assert!(lost(file), "{file}") }
        for file in ["example.org%2Fa%2Fb", "Object%E2%80%93relational", "limit", "0", "AGENTS.md"] { assert!(!lost(file), "{file}") }
    }

    #[test]
    fn a_passage_stands_behind_the_sentence_to_which_it_led() {
        let path = "file/type/row%2Fexample.org%2Fa";
        assert_eq!(led(path), Some(("file/type/row".into(), "example.org/a".into())));
        for other in ["file/type/row", "file/example.org%2Fa", "file/row/example.org%2Fa", "file/type/row%2Fexample", "file/type/row%2Fexample.org%2Fa%23b"] { assert_eq!(led(other), None, "{other}") }
        assert!(lost("row%2Fexample.org%2Fa%23b") && !lost("row%2Fexample.org%2Fa"));
        assert_eq!(open(path), Some(true));
        assert!(sentences([path, "file/type/row"].into_iter()) == [("file", "type/row")] && examples([path].into_iter()).is_empty());
        assert_eq!(fragment("One in-line.\nA b c d e f g h i j k l m."), "#:~:text=One%20in%2Dline.&text=A%20b%20c%20d%20e%20f,h%20i%20j%20k%20l%20m.");
        assert_eq!(astray(path, "A row of papers.\nWhat comes first?\n"), None);
        for text in ["", "A row.\n\nWhy.", "a row of papers.", "A row"] { assert!(astray(path, text).unwrap().contains("whole sentence"), "{text}") }
        let all = library(&[("file/type/row", "A file is a row"), ("file/order/name", "Each name keeps the order"), ("row/type/group", "A row is a group")]);
        let mut word = Word { meaning: vec!["A file is a Row".into()], blocks: [("order".into(), vec!["Each Name keeps the order".into()])].into(), ..Word::default() };
        word.led = vec![("a file is a row".into(), "example.org/a".into(), "One row.\nIt holds.".into()), ("each name keeps the order".into(), "example.org/b".into(), "In order.".into())];
        let seen = page(&word, &all, false);
        assert!(seen.contains(".\n\n- [example.org/a](https://example.org/a#:~:text=One%20row.&text=It%20holds.): “One row.” “It holds.”\n\n1. ") && seen.contains(".\n   - [example.org/b](https://example.org/b#:~:text=In%20order.): “In order.”"), "{seen}");
        assert!(!page(&word, &all, true).contains("One row"));
        let mut known = Library::default(); known.outside.insert("CIRT".into(), "CIRT https://a.org/b".into());
        for (address, name) in [("a.org/b", "CIRT"), ("en.wikipedia.org/wiki/Formal_system", "Formal system"), ("a.org/c", "a.org/c")] { assert_eq!(source(address, &known), name) }
        let heard: Vec<String> = whole(&seen).iter().map(|l| heard(l)).collect();
        assert!(heard.contains(&"A file is a row".to_string()) && heard.contains(&"Each Name keeps the order".to_string()), "{heard:?}");
    }
    #[test]
    fn a_word_can_stand_inside_of_a_wider_one() {
        let paths = ["type/refinement/inductive/type/class", "type/refinement/inductive/step/part", "type/type/group", "type/refinement/inductive/type/class%2Fexample.org%2Fa", "game/spell/dot/AGENTS.md"];
        assert_eq!(deep(paths.into_iter()), ["type/refinement/inductive"].into());
        assert_eq!(sentences(paths.into_iter()), [("type", "type/group"), ("type/refinement/inductive", "type/class"), ("type/refinement/inductive", "step/part")]);
        assert_eq!(led(paths[3]), Some((paths[0].into(), "example.org/a".into())));
        assert!(paths[..4].iter().all(|p| open(p) == Some(true)) && open("type/refinement/inductive/a.b").is_none());
        assert_eq!(title("type/refinement/inductive", None).0, "inductive refinement type");
        for (folder, name, good) in [("relation/equivalence/partial", "PER", true), ("relation/equivalence/partial", "Partial equivalence relation", true), ("relation/equivalence/partial", "EPR", false), ("type/refinement/inductive/calculus", "CIRT", true)] { assert_eq!(outside(folder, &format!("{name} https://a.org/b")), good, "{name}") }
        let mut all = library(&[("type/type/group", "A type is a group"), ("class/type/space", "A class is a space"), ("refinement/type/class", "A refinement is a class"), ("inductive/type/property", "Inductive is a property")]);
        all.words.insert("type/refinement/inductive".into()); all.kinds.insert("type/refinement/inductive".into(), "class".into());
        assert!(before("type/refinement/inductive", &all).contains("**inductive refinement type**  \n↓ [type](/type) + [refinement](/refinement) + [inductive](/inductive)"), "{}", before("type/refinement/inductive", &all));
        assert!(behind("type", &all).contains("widest part: [inductive refinement type](/type/refinement/inductive)\n"));
        assert_eq!(entity("An Inductive refinement type grows", &all).unwrap().2, "type/refinement/inductive");
    }
    #[test]
    fn a_broken_message_still_tells_the_order() {
        let message = "row\n\nA row is a [group](/group) of parts in which\neach one has a place.\n\n1. [latin](/latin): Ruga\nmeant a wrinkle.\n2. A row has an\n[order](/order).";
        let heard: Vec<String> = whole(message).iter().map(|l| heard(l)).filter(|l| !l.is_empty()).collect();
        assert_eq!(heard, ["row", "A row is a group of parts in which each one has a place", "latin: Ruga meant a wrinkle", "A row has an order"]);
    }
    #[test]
    fn each_kind_of_file_is_named() {
        for path in ["file/example.org%2Fa%3Fb%3D1", "file/row/example.org%2Fa", "file/type/row", "file/way", "aeneas/0", "alone/code/0", "page/main.rs", "canvas/index.html", "trial/Cargo.toml", "trial/Cargo.lock", "Noam_Chomsky/0", "AGENTS.md", ".github/workflows/publish.yml"] { assert_eq!(open(path), Some(true), "{path}") }
        for path in [".why", "file/.why", "file/type/.why", "file/.why/AGENTS.md", "file/.why/program/main.rs", "file/.why/type/row", "file/.why/key.pem", "file/.why/.env"] { assert_eq!(open(path), Some(false), "{path}") }
        for path in ["file/.env", ".github/workflows/other.yml", "file/key.pem", "file/notes.txt", ".hidden/file/0", "secret", "file/row/notes.txt", "file/row/example.org%2Fa%23b", "file/type/row/example.org%2Fa", "file/a b", "file/type/a b", "file/type/row%2", "file/notes", "file/type/row.txt", "file/Dockerfile", "file/deep/main.rs", "file/.WHY/AGENTS.md", "file//row"] { assert_eq!(open(path), None, "{path}") }
    }

    #[test]
    fn each_text_fits_its_form() {
        for (path, text) in [("file/type/row", "A file is a row"), ("file/code/0", "one\n\ttwo"), ("file/main.rs", "fn main() {\n}"), ("file/example.org%2Fa", "A file.\n\nWhy.")] { assert_eq!(unfit(path, text), None, "{path}") }
        for (path, text) in [("file/type/row", ""), ("file/type/row", "A file\nis a row"), ("file/type/row", "A \0 file"), ("file/main.rs", "\u{fffd}"), ("file/main.rs", "\u{1b}[31m")] { assert!(unfit(path, text).is_some(), "{path} {text:?}") }
        assert!(unfit("file/type/row", &"word ".repeat(26)).unwrap().contains("one line"));
    }

    #[test]
    fn what_nobody_may_see_is_found() {
        let row = concat!("aB3dE6gH9jK2mN", "5pQ8sT1vW4yZ7b");
        for text in [concat!("in /Us", "ers/somebody/file"), concat!("(/ho", "me/somebody)"), concat!("/var/fol", "ders/48/x"), concat!("write to a.b", "@example.org"), concat!("-----", "BEGIN OPENSSH PRIVATE KEY-----"), &format!("gh{}{}", "p_", &row[..20]), &format!("key=s{}{}", "k-", &row[..18]), &format!("AK{}{}", "IA", "ABCDEFGHIJKLMNOP"), row, "a\u{202e}b", "a\u{e0041}b", "a\u{fe0f}b"] { assert!(hidden(text).is_some(), "{text}") }
        for text in ["A file is a row", "a task-with-a-very-long-name-here", "sk-", "@media", "a@b", "https://x:$TOKEN@github.com/a/b", GITHUB, "4b67512dc327f9aae0d2f5f1d6576d36e5902df555c7cce11f7603bf52f512ad", "“é” ↑ 我"] { assert_eq!(hidden(text), None, "{text}") }
    }

    #[test]
    fn a_link_to_a_proposal_becomes_its_word() {
        for (from, to) in [("a [row](https://github.com/a/b/pull/7) b", "a row b"), ("[a](https://github.com/a/b) [b](https://github.com/a/b/pull/7).", "[a](https://github.com/a/b) b."), ("[a](https://github.com/a/b/pull/7", "[a](https://github.com/a/b/pull/7"), ("[two\nwords](https://github.com/a/b/pull/7)", "two\nwords"), ("no link", "no link")] { assert_eq!(unlinked(from), to) }
    }

    /// The words of a small dictionary, each file with its path and its text.
    fn library(files: &[(&str, &str)]) -> Library {
        let mut all = Library::default();
        for (path, text) in files { let (word, rest) = path.split_once('/').unwrap(); all.words.insert(word.into()); all.past(word, rest, text) }
        all.origins();
        all
    }
    const FILES: [(&str, &str); 7] = [("group/type/part", "A group is a part"), ("part/type/group", "A part is a group"), ("page/type/part", "A page is a part of a text"), ("page/latin/pangere", "Pangere meant to fasten"), ("pangere/type/word", "Pangere is a Latin word for fastening"), ("pangere/indoeuropean/pag", "The root pag meant to fasten"), ("pag/type/word", "Pag is an Indoeuropean word for fastening")];

    #[test]
    fn arrows_lead_up_to_the_widest_kind_and_down_to_the_root() {
        assert_eq!(before("page", &library(&FILES)), "↑ [group](/group)  \n↑ [part](/part)  \n**page**  \n↓ Latin [pangere](/pangere) “fastening”  \n↓ Indo-European [pag](/pag) “fastening”\n\n");
        assert_eq!(before("pag", &library(&FILES)), "");
    }

    #[test]
    fn a_word_shows_what_grew_from_it_and_its_kinds() {
        let all = library(&FILES);
        assert!(behind("pag", &all).starts_with("\nEverything here that grew from it:\n\n1. Latin [pangere](/pangere) “fastening”\n   1. English [page](/page)\n"));
        assert_eq!(behind("part", &all), "\nKinds of **part**: [group](/group), [page](/page)\n");
    }

    #[test]
    fn a_word_that_waits_has_no_link() {
        assert_eq!(before("page", &library(&FILES[..4])), "↑ [group](/group)  \n↑ [part](/part)  \n**page**  \n↓ Latin pangere\n\n");
    }

    #[test]
    fn nothing_private_leaves() {
        let place = env::temp_dir().join(format!("page-test-{}", std::process::id()));
        // One test sets these, before any other one starts Git, so no thread reads them at the same time.
        unsafe { for (k, v) in [("GIT_DIR", place.to_str().unwrap()), ("GIT_AUTHOR_NAME", "t"), ("GIT_AUTHOR_EMAIL", concat!("t", "@users.noreply.github.com")), ("GIT_COMMITTER_NAME", "t"), ("GIT_COMMITTER_EMAIL", concat!("t", "@users.noreply.github.com"))] { env::set_var(k, v) } }
        run(&["init", "-q", "--bare", "--object-format=sha256", place.to_str().unwrap()], "");
        let page = [("row/type/group", "A row is a group of parts"), ("file/type/row", "A file is a row of statements")];
        // What strangers have already: a page and, behind it, the sentences from which it was made.
        let old = state(&page[..1], "row (#1)", "");
        run(&["update-ref", "refs/heads/first", &state(&page[..1], "page", "")], "");
        let tree = run(&["rev-parse", &format!("{old}^{{tree}}")], "");
        let copy = run(&["commit-tree", &tree, "-p", "refs/heads/first", "-p", &old, "-m", "row"], "");
        run(&["update-ref", "refs/heads/copy", &copy], "");

        let message = format!("file (#2)\n\nA file is a row of statements.\n\n---\n\n> {SECRET}\n");
        let merged = state(&[&page[..], &[("file/.why", SECRET)]].concat(), &message, &old);
        publish(&merged).unwrap();
        let leaves = run(&["rev-list", "--objects", "main", "^copy"], "");
        assert!(!leaves.contains(&merged), "the accepted commit would leave");
        for object in leaves.lines().map(|l| l.split(' ').next().unwrap()) { assert!(!run(&["cat-file", "-p", object], "").contains(SECRET), "{object} holds a private line") }
        assert_eq!(run(&["show", "main^2:file/type/row"], ""), page[1].1);
        assert!(run(&["log", "-1", "--format=%B", "main^2"], "").ends_with("A file is a row of statements."));

        // A word inside of other folders leaves with its page, and strangers who have it already keep it.
        let inside = [&page[..], &[("group/type/row", "A group is a row"), ("row/group/part/type/row", "A part group row is a row of groups"), ("row/group/part/order/file", "Its order is the one of a file"), ("order/type/row", "An order is a row")]].concat();
        publish(&state(&inside, "part group row (#2)", &old)).unwrap();
        assert!(run(&["show", "main:row/group/part/AGENTS.md"], "").contains("**part group row**"));
        let had = run(&["rev-parse", "refs/heads/copy"], "");
        run(&["update-ref", "refs/heads/copy", "main"], "");
        publish(&state(&[&inside[..], &[("file/order/row", "The order of a file is a row")]].concat(), "file (#3)", "main^2")).unwrap();
        run(&["update-ref", "refs/heads/copy", &had], "");
        assert!(publish(&state(&[&inside[..], &[("row/group/part/AGENTS.md", "By hand")]].concat(), "part group row (#2)", &old)).is_err());

        // The top of a stack repeats the pages of all its words below its line, and this alone does not stop it. A reason in between stays private.
        let long = "A row is a group of parts in which each part has exactly one place before or behind every other part";
        let shown = format!("row (#3)\n\nA row.\n\n---\n\n{WHOLE}\n\n{long}\n\n> {SECRET}\n");
        publish(&state(&[("row/type/group", long)], &shown, &old)).unwrap();
        assert!(publish(&state(&[("row/type/group", long), ("row/part/group", SECRET)], &shown, &old)).unwrap_err().contains("private line"));

        // A merge breaks long lines. Then a part of a public sentence stands alone in the list of changes, and a private line can be the rest of a quotation.
        let broken = format!("row (#4)\n\nA row.\n\n---\n\n{CHANGED}\n\nNew:\n- {}\n{}\n\n> It has a reason, and this one goes on:\n{SECRET}\n", &long[..20], &long[21..]);
        assert!(long[21..].len() > 60, "the part is long enough to count");
        publish(&state(&[("row/type/group", long)], &broken, &old)).unwrap();
        assert!(publish(&state(&[("row/type/group", long), ("row/part/group", SECRET)], &broken, &old)).unwrap_err().contains("private line"));

        // An expression leaves with the words that somebody wrote and with our reason.
        let (words, file) = ([("row/type/group", "A row is a group of parts"), ("group/type/row", "A group is a row")], "row/group/example.org%2Fa");
        let with = |file: &str, text: &str| state(&[words[0], words[1], (file, text)], &format!("row\n\n---\n\n> {SECRET}\n"), &old);
        publish(&with(file, "Each row is a group.\n\nIt says the same.")).unwrap();
        assert!(run(&["show", "main:row/group/AGENTS.md"], "").ends_with("says “Each row is a group.”. It says the same."));
        assert_eq!(run(&["ls-tree", "-r", "--name-only", "main^2"], ""), format!("group/type/row\n{file}\nrow/type/group"));
        assert!(publish(&with(file, "")).unwrap_err().contains("needs a line"));
        assert!(publish(&with(file, "Each row is a line.\n\nIt differs.")).unwrap_err().contains("letter by letter"));
        assert!(publish(&with("row/line/example.org%2Fa", "Each row is a line.\n\nSame.")).unwrap_err().contains("page of its own first"));

        // A folder `.why` can hold anything: reasons, a program that shares a line with a public one, and even a file that looks like a sentence. Nothing of it leaves.
        let shared = "fn shared_by_a_public_and_a_private_program_and_long_enough_to_count() {}";
        let folder = [("file/.why/AGENTS.md", SECRET), ("file/.why/program/main.rs", shared), ("file/.why/build", "A build"), ("file/.why/type/row", "A hidden row"), ("file/.why/key.pem", "x"), ("file/main.rs", shared)];
        publish(&state(&[&page[..], &folder].concat(), &message, &old)).unwrap();
        for tree in ["main", "main^2"] { let names = run(&["ls-tree", "-r", "--name-only", tree], ""); assert!(!names.contains(".why") && !names.contains("pem") && names.contains("file/main.rs"), "{names}") }
        assert!(!run(&["show", "main:file/AGENTS.md"], "").contains("build"));
        assert!(publish(&state(&[&page[..], &folder, &[("file/part/row", SECRET)]].concat(), &message, &old)).unwrap_err().contains("private line"));
        assert!(publish(&state(&[&page[..], &[("file/part/row", "Two\nlines")]].concat(), &message, &old)).unwrap_err().contains("one line"));

        let strange = state(&[&page[..], &[("file/key.pem", "x")]].concat(), &message, &old);
        assert!(publish(&strange).unwrap_err().contains("file/key.pem"));
        let repeated = state(&[&page[..], &[("file/.why", SECRET), ("file/part/row", SECRET)]].concat(), &message, &old);
        assert!(publish(&repeated).unwrap_err().contains("private line"));

        // Each of these alone stops the whole publication.
        let one = |path: &str, text: &str| publish(&state(&[&page[..], &[(path, text)]].concat(), &message, &old));
        let key = concat!("-----", "BEGIN PRIVATE KEY-----");
        let many = "A row ".repeat(200);
        for (path, text, problem) in [
            ("120000 file/part/row", "file/type/row", "no ordinary file"), ("100755 file/main.rs", "fn main() {}", "no ordinary file"),
            ("street/main.rs", "fn main() {}", "no first sentence"), ("file/type/row/notes", "A file has notes", "no first sentence"), ("file/row/AGENTS.md", "By hand", "by hand"), ("file/AGENTS.md", "By hand", "by hand"), ("File/type/row", "A File is a row", "only in capitals"), ("File/part/row", "A File has a row", "no first sentence"),
            ("file/part/row", many.as_str(), "longer than a sentence"), ("file/part/row", "A row\u{200b} hides", "not for strangers"), ("file/main.rs", key, "not for strangers"),
            ("file/part/row", "It stands in hidden street", "never leaves"), ("file/part/Hidden-Street", "It stands there", ""),
        ] { let said = one(path, text); if problem.is_empty() { said.unwrap(); } else { assert!(said.as_ref().is_err_and(|e| e.contains(problem)), "{path}: {said:?}") } }
        // A message leaves without its private part, and a link to a proposal becomes a plain word.
        let told = |above: &str| publish(&state(&page, &format!("file (#2)\n\n{above}\n\n---\n\nWhy.\n"), &old));
        told("A [row](https://github.com/a/b/pull/12) of [parts](https://example.org/).").unwrap();
        assert!(run(&["log", "-1", "--format=%B", "main^2"], "").ends_with("A row of [parts](https://example.org/)."));
        assert!(told("It stands in Hidden Street.").unwrap_err().contains("the message"));
        // The last look finds the same without any help from the steps before it, here a private commit that would leave by a mistake.
        assert!(look("copy", &merged, &BTreeSet::new(), &[]).unwrap_err().contains("private part") || look("copy", &merged, &BTreeSet::new(), &[]).unwrap_err().contains("commits would leave"));
        let bare = run(&["commit-tree", &format!("{merged}^{{tree}}"), "-p", "copy", "-m", "file"], "");
        let pair = run(&["commit-tree", &format!("{copy}^{{tree}}"), "-p", &bare, "-m", "file"], "");
        assert!(look("copy", &pair, &BTreeSet::new(), &[]).unwrap_err().contains(".why"));
        // Without the list of what never leaves, nothing leaves.
        assert!(publish(&state(&page, "without the list", &old)).unwrap_err().contains("is missing"));
        std::fs::remove_dir_all(place).unwrap();
    }
}
