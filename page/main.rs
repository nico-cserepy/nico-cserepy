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
/// The commits tell the story of a page. The message that says the largest part of its sentences decides the order, and the newest one of several.
pub fn tell<'a>(commit: &str, words: impl Iterator<Item = &'a mut Word>, all: &Library) {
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
/// The name of a word that the dictionary defines itself is one word. Each longer one that the principal has approved stands here.
const APPROVED: [&str; 5] = ["archetype-system", "controlled-natural-language", "impedance-mismatch", "internal-representation", "natural-language-snark"];
fn single(name: &str) -> bool { !name.contains('-') || APPROVED.contains(&name) }
/// Everything that keeps a page from being a page.
pub fn wrong(name: &str, word: &Word, all: &Library) -> Vec<String> {
    let mut found = vec![];
    if word.thing.is_none() && !single(name) { found.push(format!("{name} is a term with more than one word")) }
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
pub struct Word { pub thing: Option<String>, pub meaning: Vec<String>, pub blocks: BTreeMap<String, Vec<String>>, pub code: String, pub order: Vec<String> }
#[derive(Default)]
pub struct Library { pub words: BTreeSet<String>, pub uses: BTreeMap<String, usize>, pub outside: BTreeMap<String, String>, pub keywords: BTreeSet<String>, pub parts: BTreeMap<String, BTreeSet<String>>, pub coming: BTreeSet<String>, pub old: BTreeMap<String, String>, pub tongues: BTreeSet<String>, pub older: BTreeMap<String, (String, String)>, pub grown: BTreeMap<String, Vec<String>>, pub ways: BTreeMap<String, Vec<String>>, pub kinds: BTreeMap<String, String>, pub waits: BTreeMap<String, String> }
impl Library {
    /// The words that the names of the files use although no page explains them yet, because their proposals still wait.
    /// An older text of a word explains it too. A folder that only holds the older texts of other words explains nothing itself.
    pub fn expect(&mut self, paths: &[&str]) {
        self.words.extend(paths.iter().filter_map(|p| p.strip_suffix("/AGENTS.md")).filter(|w| !w.contains('/')).map(String::from));
        let parts = sentences(paths.iter().copied());
        self.words.extend(parts.iter().map(|p| p.0.to_string()));
        for (_, path) in &parts { for word in path.split('/').filter(|w| !w.bytes().all(|c| c.is_ascii_digit())) { if self.words.insert(word.into()) { self.coming.insert(word.into()); } } }
        self.tongues.extend(TONGUES.map(String::from));
    }
    /// Keeps what a sentence says about the past: the language and the sense of an older word, or the older words from which a word grew.
    /// `origins` has to run after the last sentence, because only then every older word is known.
    pub fn past(&mut self, word: &str, path: &str, text: &str) {
        let Some((role, _)) = path.split_once('/') else { return };
        if role == TYPE { self.kinds.insert(word.into(), path[TYPE.len() + 1..].into()); if let Some(older) = older(text) { self.older.insert(word.into(), older); } } else { self.grown.entry(word.into()).or_default().push(path.into()) }
    }
    /// Only a language or a prefix as the role leads into the past, and only to a word that some older language really had.
    /// English also joins words that are still alive, such as the log in blog.
    pub fn origins(&mut self) {
        self.words.extend(self.grown.keys().cloned());
        self.tongues.extend(TONGUES.map(String::from));
        let Library { older, tongues, grown, words, waits, .. } = self;
        for list in grown.values_mut() {
            let mut found: Vec<(bool, String)> = list.iter().filter_map(|p| p.split_once('/')).filter(|p| (p.0 == PREFIX || tongues.contains(p.0)) && {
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
    let column: Vec<String> = kinds.iter().rev().map(|k| format!("↑ {}", shown(k, all))).chain([this]).chain(down(name, all, 0)).collect();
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
    if !below.is_empty() { out += &format!("\nKinds of **{}**: {}\n", title(name, all.outside.get(name)).0, below.join(", ")) }
    out
}
/// A page as a reader sees it. The page of deprecations also lists every deprecated word with its reason, which stands on the page of that word.
pub fn write(name: &str, word: &Word, all: &Library) -> String {
    let list: Vec<String> = all.old.iter().filter(|_| name == OLD).map(|(old, why)| format!("[{old}](/{old}): {why}.")).collect();
    let text = before(name, all) + &page(word, all, false) + &behind(name, all);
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
/// Which files may go to strangers. Each kind that may is named here, and every other one stops the publication, so nobody can publish a new kind by forgetting it.
/// `None` means that nobody has decided yet, and `Some(false)` that a file stays private.
pub fn open(path: &str) -> Option<bool> {
    let parts: Vec<&str> = path.split('/').collect();
    let name = parts[parts.len() - 1];
    if name == WHY { return Some(false) }
    if ["LICENSE.txt", ".github/workflows/AGENTS.md", ".github/workflows/publish.yml", ".github/workflows/component.yml"].contains(&path) { return Some(true) }
    if parts.iter().any(|p| p.starts_with('.') || p.is_empty()) { return None }
    let kind = name.rsplit_once('.').map(|n| n.1);
    match parts.len() {
        1 => ["AGENTS.md", "README.md"].contains(&name).then_some(true),
        // A sentence, the name of something from outside, the way of a word, a program, or an older text.
        _ => (["AGENTS.md", "README.md"].contains(&name) || kind.is_none() && parts.len() < 4 || kind.is_some_and(|k| ["rs", "wgsl", "html"].contains(&k))).then_some(true),
    }
}
/// The private lines of a commit: every line of a file `.why`, and what the message of a merge says below its line. No published file may repeat one.
fn private(commit: &str, files: &[(String, String, String)]) -> BTreeSet<String> {
    let why = contents(&files.iter().filter(|f| open(&f.2) == Some(false)).map(|f| f.1.clone()).collect::<Vec<_>>());
    let log = String::from_utf8_lossy(&git(&["log", "--format=%B%x00", commit], b"")).into_owned();
    // Three sections repeat what is public, and only a quotation in them is private. A merge breaks long lines, so a quotation goes on until the next empty line.
    let own = |text: &str| { let (mut made, mut quoted) = (false, false); text.lines().filter(|l| { if l.starts_with("## ") { made = [CODED, WHOLE, CHANGED].contains(&l.trim()) } quoted = l.starts_with("> ") || quoted && !l.trim().is_empty(); !made || quoted }).map(String::from).collect::<Vec<_>>() };
    why.iter().map(String::as_str).chain(log.split('\0').filter_map(|m| m.split_once(LINE)).map(|m| m.1)).flat_map(own).collect::<Vec<_>>().iter().map(|l| l.trim_start_matches("> ").trim()).filter(|l| l.len() > 60).map(String::from).collect()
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
    let blobs: BTreeMap<&str, &str> = files.iter().map(|f| (f.2.as_str(), f.1.as_str())).collect();
    let parts = sentences(blobs.keys().copied());
    let paths: Vec<String> = parts.iter().map(|(word, path)| format!("{word}/{path}")).collect();
    let mut words: BTreeMap<String, Word> = BTreeMap::new();
    let texts = contents(&paths.iter().map(|p| blobs[p.as_str()].to_string()).collect::<Vec<_>>());
    for ((word, path), text) in parts.iter().zip(&texts) { place(words.entry(word.to_string()).or_default(), path, text.trim_end().into()) }
    gone.extend(paths);
    let mut all = Library::default();
    for (folder, word) in &words { all.words.insert(folder.clone()); if let Some(thing) = &word.thing { all.outside.insert(folder.clone(), thing.clone()); } if keyword(&word.code) { all.keywords.insert(folder.clone()); } for block in word.blocks.keys() { all.add(folder, block) } }
    for (folder, path) in &parts { if path.split_once('/').is_some_and(|p| p.0 == OLD) { let why = words[*folder].blocks[OLD].join(". "); let (_, why) = stored(&why, &all); all.old.insert(folder.to_string(), why); } }
    all.tongues = parts.iter().filter(|p| p.1 == TONGUE).map(|p| p.0.to_string()).collect();
    for ((word, path), text) in parts.iter().zip(&texts) { all.past(word, path, text.trim_end()) }
    all.origins();
    let ways: Vec<(&str, &str)> = blobs.iter().filter_map(|(path, blob)| path.split_once('/').filter(|p| p.1 == WAY).map(|p| (p.0, *blob))).collect();
    for ((word, _), text) in ways.iter().zip(contents(&ways.iter().map(|w| w.1.to_string()).collect::<Vec<_>>())) { all.way(word, &text) }
    all.expect(&blobs.keys().copied().collect::<Vec<_>>());
    tell(&args[1], words.values_mut(), &all);
    for (folder, word) in &words {
        new.push(("100644".into(), format!("{folder}/AGENTS.md"), write(folder, word, &all)));
        new.push(("120000".into(), format!("{folder}/README.md"), "AGENTS.md".into()));
    }
    // The first page explains the name above it. Both files are the same blob, because a profile may not follow a link between files.
    for name in words.get(FIRST).map_or(vec![], |_| vec!["AGENTS.md", "README.md"]) { new.push(("100644".into(), name.into(), write(FIRST, &words[FIRST], &all))) }
    // Every file passes here on its way to strangers, whoever has proposed it. One hidden thing stops the whole publication.
    // Older texts have names of many kinds. One that strangers already have under the same name may stay.
    let known: BTreeSet<String> = args.get(4).map(|copy| String::from_utf8(git(&["ls-tree", "-r", "-z", "--name-only", &format!("{copy}^2")], b"")).unwrap().split('\0').map(String::from).collect()).unwrap_or_default();
    let may = |path: &str| open(path).or(known.contains(path).then_some(true));
    let strange: Vec<&str> = files.iter().filter(|f| args.len() > 4 && may(&f.2).is_none()).map(|f| f.2.as_str()).collect();
    if !strange.is_empty() { return Err(format!("nobody has said whether these may be published: {}", strange.join(" "))) }
    let secret = private(&args[1], &files);
    let files: Vec<_> = files.into_iter().filter(|f| may(&f.2) != Some(false)).collect();
    let shown: Vec<_> = files.iter().filter(|f| !f.2.starts_with(".github/")).collect();
    let bad: Vec<&str> = shown.iter().zip(contents(&shown.iter().map(|f| f.1.clone()).collect::<Vec<_>>())).filter(|(f, text)| hidden(text) || hidden(&f.2)).map(|(f, _)| f.2.as_str()).collect();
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
        stream.extend(commit("refs/sentences", new.len() + 1, message.split(LINE).next().unwrap().trim()));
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
    // The last look, at what the next step really sends: every commit that strangers do not have yet, with all its files and its message.
    if let Some(copy) = args.get(4) {
        for made in String::from_utf8(git(&["rev-list", &args[2], &format!("^{copy}")], b"")).unwrap().lines() {
            let names = String::from_utf8(git(&["ls-tree", "-r", "-z", "--name-only", made], b"")).unwrap();
            let message = String::from_utf8_lossy(&git(&["log", "-1", "--format=%B", made], b"")).into_owned();
            let leak: Vec<&str> = names.split('\0').filter(|p| !p.is_empty() && may(p) != Some(true)).chain(message.lines().filter(|l| *l == "---" || secret.contains(l.trim_start_matches("> ").trim()))).collect();
            if !leak.is_empty() { return Err(format!("would leave with {made}: {}", leak.join(" "))) }
        }
    }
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
        for (path, text) in files { stream += &format!("M 100644 inline {path}\ndata {}\n{text}\n", text.len()) }
        run(&["fast-import", "--quiet", "--force"], &(stream + "\n"));
        run(&["rev-parse", "refs/heads/draft"], "")
    }
    fn publish(commit: &str) -> Result<String, String> { make(&["make", commit, "refs/heads/main", "file (#2)", "copy"].map(String::from)) }

    #[test]
    fn only_an_approved_name_has_two_words() {
        assert!(single("archetype"));
        assert!(APPROVED.iter().all(|name| single(name)));
        assert!(!single("archetype-row"));
    }

    #[test]
    fn a_broken_message_still_tells_the_order() {
        let message = "row\n\nA row is a [group](/group) of parts in which\neach one has a place.\n\n1. [latin](/latin): Ruga\nmeant a wrinkle.\n2. A row has an\n[order](/order).";
        let heard: Vec<String> = whole(message).iter().map(|l| heard(l)).filter(|l| !l.is_empty()).collect();
        assert_eq!(heard, ["row", "A row is a group of parts in which each one has a place", "latin: Ruga meant a wrinkle", "A row has an order"]);
    }
    #[test]
    fn each_kind_of_file_is_named() {
        for path in ["file/type/row", "file/way", "aeneas/0", "alone/code/0", "page/main.rs", "canvas/index.html", "AGENTS.md", ".github/workflows/publish.yml"] { assert_eq!(open(path), Some(true), "{path}") }
        for path in [".why", "file/.why", "file/type/.why"] { assert_eq!(open(path), Some(false), "{path}") }
        for path in ["file/.env", ".github/workflows/other.yml", "file/key.pem", "file/notes.txt", ".hidden/file/0", "secret"] { assert_eq!(open(path), None, "{path}") }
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
        unsafe { for (k, v) in [("GIT_DIR", place.to_str().unwrap()), ("GIT_AUTHOR_NAME", "t"), ("GIT_AUTHOR_EMAIL", "t"), ("GIT_COMMITTER_NAME", "t"), ("GIT_COMMITTER_EMAIL", "t")] { env::set_var(k, v) } }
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

        let strange = state(&[&page[..], &[("file/key.pem", "x")]].concat(), &message, &old);
        assert!(publish(&strange).unwrap_err().contains("file/key.pem"));
        let repeated = state(&[&page[..], &[("file/.why", SECRET), ("file/part/row", SECRET)]].concat(), &message, &old);
        assert!(publish(&repeated).unwrap_err().contains("private line"));
        std::fs::remove_dir_all(place).unwrap();
    }
}
