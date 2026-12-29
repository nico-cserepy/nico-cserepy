use std::collections::BTreeMap;

#[derive(Clone, Default, Debug, PartialEq)]
pub struct Page { pub word: String, pub imports: Vec<Vec<String>>, pub asset: String, pub meaning: Vec<String>, pub history: Vec<String>, pub blocks: Vec<(String, Vec<String>)>, pub line: String, pub code: Vec<(String, String)>, pub names: BTreeMap<String, String> }

pub struct Reading { pub pages: Vec<(Page, String)>, pub rest: Vec<String> }

const GENERAL: [&str; 7] = ["a", "an", "every", "each", "any", "no", "all"];
const ARTICLES: [&str; 9] = ["a", "an", "the", "every", "each", "any", "all", "some", "one"];
const LIMITS: [&str; 24] = ["that", "which", "who", "whose", "whom", "where", "when", "of", "in", "for", "with", "without", "from", "by", "to", "on", "at", "between", "about", "under", "as", "into", "made", "built"];
const PERSONS: [&str; 16] = ["i", "we", "you", "me", "us", "my", "our", "your", "he", "she", "his", "her", "today", "yesterday", "tomorrow", "now"];
const SOURCES: [&str; 12] = ["latin", "greek", "french", "english", "german", "norse", "germanic", "dutch", "italian", "arabic", "century", "etymology"];

pub fn title(word: &str) -> String { let name = word.rsplit('/').next().unwrap().replace('-', " "); let mut signs = name.chars(); signs.next().map_or(String::new(), |c| c.to_uppercase().chain(signs).collect()) }
pub fn heading(line: &str) -> Option<&str> { line.strip_prefix('[')?.split_once("](/")?.1.strip_suffix(')').filter(|w| !w.contains([')', ' '])) }
fn name(line: &str) -> String { line.trim_start_matches(['#', ' ', '[']).split("](").next().unwrap_or("").into() }
pub fn asset(line: &str) -> Option<(String, String, String)> { let (name, address) = line.strip_prefix('[')?.split_once("](https://")?; let address = address.strip_suffix(')').filter(|a| !a.contains(' ') && !a.starts_with("github.com/nico-cserepy/"))?; Some((name.to_lowercase().replace(' ', "-"), name.into(), format!("https://{address}"))) }
pub fn import(line: &str) -> bool { line.starts_with('[') && line.split_once("](").is_some_and(|l| l.1.starts_with("https://")) }
fn language<'a>(lines: &[&'a str]) -> Option<&'a str> { ["[code](/code)", "[rust](/language)", "[wgsl](/language)", "[shell](/language)"].contains(&lines.first()?.to_lowercase().as_str()).then_some(())?; lines.get(1)?.trim().strip_prefix("```").filter(|k| !k.is_empty()) }

pub fn sentences(line: &str) -> Vec<String> {
    let mut line = line.trim(); while let Some(rest) = ["- ", "* ", "#", "> "].iter().find_map(|b| line.strip_prefix(b)) { line = rest.trim_start() }
    if let Some((number, rest)) = line.split_once(". ") { if number.len() < 3 && number.chars().all(|c| c.is_ascii_digit()) { line = rest } }
    let line = line.replace("**", ""); let mut found = vec![]; let mut start = 0; let signs: Vec<(usize, char)> = line.char_indices().collect();
    for (i, &(at, sign)) in signs.iter().enumerate() {
        if !".?!".contains(sign) { continue }
        let end = signs[i + 1..].iter().take_while(|s| "\"')”*".contains(s.1)).count() + i + 1; let before = line[start..at].rsplit([' ', '(']).next().unwrap_or("");
        let next: Vec<char> = signs[end.min(signs.len())..].iter().take(2).map(|s| s.1).collect();
        let short = sign == '.' && (before.contains('.') || before.chars().count() == 1 && before != "I" || ["Mr", "Mrs", "Dr", "St", "vs", "etc", "cf"].contains(&before));
        if !short && next.first() == Some(&' ') && next.get(1).is_some_and(|c| c.is_uppercase() || "[\"“`".contains(*c)) { let stop = signs[end].0; found.push(line[start..stop].trim().to_string()); start = stop; }
    }
    found.push(line[start..].trim().to_string()); found.retain(|s| !s.is_empty()); found
}
fn plain(text: &str) -> String {
    let mut out = String::new(); let mut rest = text;
    while let Some(i) = rest.find("](/") { let Some(j) = rest[i..].find(')') else { break }; let open = rest[..i].rfind('[').unwrap_or(0); out += &rest[..open]; out += rest[open..i].trim_start_matches('['); rest = &rest[i + j + 1..]; }
    out + rest
}
fn words(text: &str) -> Vec<String> { text.split_whitespace().map(|w| w.trim_matches(|c: char| !c.is_alphanumeric() && c != '-').to_lowercase() + if w.ends_with([',', ';', ':']) { "," } else { "" }).filter(|w| !w.is_empty()).collect() }
fn bare(word: &str) -> &str { word.trim_end_matches(',') }
fn singular(word: &str) -> Vec<String> {
    let word = bare(word); let mut found = vec![word.to_string()];
    if let Some(stem) = word.strip_suffix("ies") { found.push(format!("{stem}y")) } if let Some(stem) = word.strip_suffix("ices") { found.push(format!("{stem}ix")); found.push(format!("{stem}ex")) } if let Some(stem) = word.strip_suffix("es") { found.push(stem.into()) }
    if let Some(stem) = word.strip_suffix('s').filter(|s| !s.ends_with('s')) { found.push(stem.into()) } found
}

struct Known(BTreeMap<String, String>);
impl Known {
    fn at(&self, tokens: &[String]) -> Option<(String, usize)> {
        (1..=3.min(tokens.len())).rev().find_map(|n| { if tokens[..n - 1].iter().any(|t| t.ends_with(',')) { return None }
            let lead: Vec<&str> = tokens[..n - 1].iter().map(|t| t.as_str()).collect();
            singular(&tokens[n - 1]).iter().find_map(|last| self.0.get(&lead.iter().copied().chain([last.as_str()]).collect::<Vec<_>>().join("-"))).map(|p| (p.clone(), n)) })
    }
}

fn ordered(sentence: &str) -> Option<String> {
    let (_, order) = sentence.split_once("define ").or_else(|| sentence.split_once("Define "))?; let (word, meaning) = order.split_once(" as ")?; if word.split(' ').count() > 3 || word.contains([',', '.']) || !["a ", "an ", "the "].iter().any(|a| meaning.starts_with(a)) { return None }
    let word = word.trim_matches(['"', '“', '”', '`']); let word = ["a ", "an ", "the "].iter().find_map(|a| word.strip_prefix(a)).unwrap_or(word); let article = if word.starts_with(['a', 'e', 'i', 'o', 'A', 'E', 'I', 'O']) { "An" } else { "A" };
    Some(format!("{article} {word} is {}.", meaning.trim_end_matches(['.', '!'])))
}
fn calm(mut tokens: Vec<String>) -> Vec<String> {
    if let Some(i) = tokens.iter().take(4).position(|t| t.ends_with(',')) { if let Some(n) = tokens[i + 1..].iter().take(3).position(|t| t.ends_with(',')) { if tokens.get(i + n + 2).is_some_and(|t| ["is", "are", "means"].contains(&t.as_str())) { tokens.drain(i + 1..i + n + 2); tokens[i] = bare(&tokens[i]).into(); } } }
    tokens
}
struct Subject { word: String, new: bool, sign: String, verb: usize }
fn subject(tokens: &[String], known: &Known) -> Option<Subject> {
    let first = tokens.first()?.as_str(); let from = usize::from(ARTICLES.contains(&first) || first == "no"); let is = |t: &String| ["is", "are", "means", "mean"].contains(&t.as_str());
    let copula = tokens.iter().position(is); let limit = tokens.iter().position(|t| LIMITS.contains(&t.as_str())); let found = known.at(&tokens[from..]);
    if first == "the" && !(limit.is_some_and(|l| l < 5 && tokens.get(l + 1).is_some_and(|t| GENERAL.contains(&t.as_str())) && copula.is_some_and(|c| l < c))) { return None }
    if let Some((word, n)) = &found { let verb = from + n; let next = tokens.get(verb)?;
        let many = bare(&tokens[verb - 1]) != word.rsplit('/').next()?.rsplit('-').next()?;
        let bound = LIMITS.contains(&next.as_str()); let verb_at = verb; let verb = if bound { copula.filter(|c| *c < 12)? } else { verb };
        let shaped = is(next) && tokens.get(verb_at + 1).is_some_and(|t| ARTICLES[..3].contains(&t.as_str())) && tokens[verb_at + 1..].iter().any(|t| LIMITS.contains(&t.as_str()));
        if (from == 1 || many || shaped || bound) && (tokens[verb].ends_with('s') || many || first == "no" || first == "all" || ["are", "can", "must", "may", "has"].contains(&tokens[verb].as_str())) { return Some(Subject { word: word.clone(), new: false, sign: first.into(), verb }) } }
    let copula = copula?; let end = limit.filter(|l| *l < copula).unwrap_or(copula); if end <= from || end - from > 3 || copula - end > 8 || tokens[copula] != "is" { return None }
    let name: Vec<&str> = tokens[from..end].iter().map(|t| t.as_str()).collect();
    if name.iter().any(|t| t.ends_with(',') || PERSONS.contains(t) || ["it", "they", "there", "here", "what", "that", "not", "and", "or", "only", "one"].contains(t)) || from == 0 && name.len() > 1 { return None }
    Some(Subject { word: name.join("-"), new: true, sign: first.into(), verb: copula })
}

fn kinds(tokens: &[String], known: &Known) -> Option<String> {
    let mut parts: Vec<Vec<String>> = vec![vec![]]; let mut i = 0; let mut fresh = true;
    while i < tokens.len() {
        let token = tokens[i].as_str();
        if !fresh { match bare(token) { "or" => { parts.push(vec![]); fresh = true } "and" | "but" => fresh = true, _ => return None } i += 1; continue }
        if ["either", "both", "always", "also"].contains(&token) { i += 1; continue }
        let not = token == "not"; if not { i += 1 } if token == "no" { return None }
        let article = tokens.get(i).is_some_and(|t| ["a", "an"].contains(&t.as_str())); if article { i += 1 } let rest = tokens.get(i..).filter(|r| !r.is_empty())?;
        let (word, n) = match known.at(rest) { Some(w) => w, None if article && (rest.len() == 1 || ["or", "and", "but"].contains(&rest[1].as_str())) => (bare(&rest[0]).into(), 1), None => return None };
        let name = word.rsplit('/').next()?.replace('-', "_"); parts.last_mut()?.push(if not { format!("!{name}") } else { name }); i += n; fresh = tokens[i - 1].ends_with(',') && false;
    }
    if fresh { return None }
    let many = parts.len() > 1; Some(parts.iter().map(|p| if many && p.len() > 1 { format!("({})", p.join(" & ")) } else { p.join(" & ") }).collect::<Vec<_>>().join(" | "))
}
fn kind(tokens: &[String], known: &Known) -> Option<String> {
    if !ARTICLES[..3].contains(&tokens.first()?.as_str()) { return None }
    let end = tokens.iter().position(|t| LIMITS.contains(&t.as_str())).unwrap_or(tokens.len()).min(tokens.iter().position(|t| t.ends_with(',')).map_or(tokens.len(), |i| i + 1));
    (1..end).find_map(|i| known.at(&tokens[i..end]).filter(|(_, n)| i + n == end)).map(|w| w.0.rsplit('/').next().unwrap().replace('-', "_"))
}
fn joined(old: &str, new: &str) -> String {
    let parts = |l: &str| l.split(" & ").map(String::from).collect::<Vec<_>>(); if old.is_empty() || old == new { return new.into() }
    let closed = |l: &str| if l.contains('|') && !(l.starts_with('(') && l.ends_with(')')) { format!("({l})") } else { l.to_string() };
    if !old.contains('|') && !new.contains('|') { let mut all = parts(old); for p in parts(new) { if !all.contains(&p) { all.push(p) } } return all.join(" & ") }
    if old.contains(&closed(new)) { old.into() } else { format!("{} & {}", closed(old), closed(new)) }
}

impl Page {
    pub fn new(word: &str) -> Page { Page { word: word.into(), ..Page::default() } }
    fn put(&mut self, place: &str, sentence: String) {
        if place == "etymology" && self.word != "etymology" { if !self.history.contains(&sentence) { self.history.push(sentence) } return }
        if place == self.word { if !self.meaning.contains(&sentence) { self.meaning.push(sentence) } return }
        match self.blocks.iter_mut().find(|b| b.0 == place) { Some(b) => if !b.1.contains(&sentence) { b.1.push(sentence) }, None => self.blocks.push((place.into(), vec![sentence])) }
    }
    pub fn read(text: &str) -> Option<Page> {
        let mut page = Page::default();
        for block in text.trim().split("\n\n") {
            let lines: Vec<&str> = block.trim().lines().collect(); let first = &lines.first()?.trim_start_matches(['#', ' ']);
            if let Some(kind) = language(&lines) { page.code.push((kind.into(), lines.get(2..lines.len().checked_sub(1)?)?.join("\n"))) }
            else if let Some((word, title, address)) = asset(first).filter(|_| page.word.is_empty()) { page.names.insert(word.clone(), title); page.word = word.clone(); page.asset = address; for s in lines[1..].iter().flat_map(|l| sentences(l)) { page.put(&word, s) } }
            else if import(first) && page.word.is_empty() { page.imports.push(lines.iter().flat_map(|l| sentences(l)).collect()) }
            else { let place = heading(first)?; page.names.insert(place.into(), name(first)); if page.word.is_empty() { page.word = place.into() } for s in lines[1..].iter().flat_map(|l| sentences(l)) { page.put(place, s) } }
        }
        page.line = page.code.iter().find(|c| c.0 != "sh" && !c.1.contains(['\n', '$', '{'])).map(|c| c.1.clone()).unwrap_or_default(); Some(page).filter(|p| !p.word.is_empty())
    }
    pub fn write(&self) -> String {
        let block = |w: &str, l: &[String]| format!("[{}](/{w})\n{}", title(w).to_lowercase(), l.join("\n")); let name = self.names.get(&self.word).filter(|n| n.to_lowercase() == title(&self.word).to_lowercase()).cloned().unwrap_or(title(&self.word));
        let head = if self.asset.is_empty() { format!("/{}", self.word) } else { self.asset.clone() }; let mut out: Vec<String> = self.imports.iter().map(|i| i.join("\n")).collect();
        out.push(format!("[{name}]({head})\n{}", self.meaning.join("\n"))); if !self.history.is_empty() { out.push(block("etymology", &self.history)) }
        out.extend(self.blocks.iter().map(|b| block(&b.0, &b.1)));
        let own = |kind: &str| self.code.iter().find(|c| c.0 == kind).map(|c| c.1.clone()); let raw = own("rust").filter(|c| c.contains(['\n', '$', '{'])); let line = raw.clone().or(Some(self.line.clone()).filter(|l| !l.is_empty()));
        for (kind, text) in [("rust", line.clone()), ("wgsl", own("wgsl").filter(|w| raw.is_some() && raw.as_ref() != Some(w))), ("sh", own("sh"))] { if let Some(text) = text { out.push(format!("[code](/code)\n```{kind}\n{text}\n```")) } }
        out.join("\n\n") + "\n"
    }
}

pub fn read(text: &str, paths: &[String], load: &dyn Fn(&str) -> Option<Page>) -> Reading {
    let mut known = Known(BTreeMap::new()); let mut sorted: Vec<&String> = paths.iter().collect(); sorted.sort_by_key(|p| std::cmp::Reverse((p.matches('/').count(), p.len())));
    for p in sorted { known.0.insert(p.rsplit('/').next().unwrap().into(), p.clone()); }
    let mut pages: Vec<(Page, String)> = vec![]; let mut rest = vec![]; let mut waiting: Vec<Vec<String>> = vec![]; let mut whole: Option<usize> = None;
    let open = |pages: &mut Vec<(Page, String)>, word: &str, new: bool| match pages.iter().position(|p| p.0.word == word) { Some(i) => i, None => { pages.push((if new { Page::new(word) } else { load(word).unwrap_or(Page::new(word)) }, String::new())); pages.len() - 1 } };
    let mut blocks: Vec<String> = vec![]; let mut inside = false; let mut done = false;
    for block in text.trim().split("\n\n") { if inside { *blocks.last_mut().unwrap() += &format!("\n\n{block}") } else { blocks.push(block.trim().into()) } if block.matches("```").count() % 2 == 1 { inside = !inside } }
    let blocks: Vec<&String> = blocks.iter().filter(|b| !b.is_empty()).collect();
    for (at, block) in blocks.iter().enumerate() {
        let lines: Vec<&str> = block.lines().map(str::trim).collect(); let first = lines[0].trim_start_matches(['#', ' ']);
        if let (Some(kind), Some(i)) = (language(&lines), whole) { if lines.len() > 3 { let body = block.lines().skip(2).take(lines.len() - 3).collect::<Vec<_>>().join("\n"); let page = &mut pages[i].0; page.code.retain(|c| c.0 != kind); if kind != "sh" && !body.contains(['\n', '$', '{']) { page.line = body.clone() } page.code.push((kind.into(), body)); } done = true; continue }
        let outside = asset(first).filter(|_| lines.len() > 1);
        if let Some(place) = outside.as_ref().map(|a| a.0.as_str()).or(heading(first)) {
            let own = outside.is_some() || !waiting.is_empty() || whole.is_none() || done; done = false; let i = if own { let i = open(&mut pages, place, false); let page = &mut pages[i].0; page.imports = std::mem::take(&mut waiting); page.meaning.clear(); page.history.clear(); page.blocks.clear(); page.line.clear(); page.code.clear(); pages[i].1 = rest.drain(..).filter(|s: &String| !words(s).iter().any(|t| PERSONS.contains(&bare(t)))).collect::<Vec<_>>().join(" "); known.0.entry(place.rsplit('/').next().unwrap().into()).or_insert(place.into()); i } else { whole.unwrap() };
            whole = Some(i); if let Some(a) = &outside { pages[i].0.asset = a.2.clone() } pages[i].0.names.insert(place.into(), name(first)); for s in lines[1..].iter().flat_map(|l| sentences(l)) { pages[i].0.put(place, plain(&s)) } continue
        }
        if lines[0].starts_with("```") || lines[0].starts_with('|') { continue }
        let all: Vec<String> = lines.iter().flat_map(|l| sentences(l)).collect();
        if import(&all[0]) && !all[0].contains("/pull/") && !all[0].contains("/issues/") { waiting.push(all.iter().map(|s| plain(s)).collect()); continue }
        if blocks.get(at + 1).and_then(|b| b.lines().next()).map(str::trim).is_some_and(|l| import(l) && !l.contains("/pull/") && !l.contains("/issues/") || heading(l).is_some()) { done = true; rest.extend(all.iter().map(|s| plain(s))); continue }
        done = true; let mut about: Option<usize> = None; let mut last: Option<usize> = None; let mut why: Vec<String> = vec![];
        for s in all {
            let s = plain(&s); let s = ordered(&s).unwrap_or(s); let tokens = calm(words(&s)); let person = tokens.iter().any(|t| PERSONS.contains(&bare(t))) || tokens.first().is_some_and(|t| ["this", "these", "those", "that"].contains(&t.as_str())); let past = |t: &String| t.ends_with("ed") || ["was", "were", "had", "did"].contains(&t.as_str());
            let old = tokens.iter().any(|t| SOURCES.contains(&bare(t))) || s.contains(" not meant") || s.starts_with("Not meant");
            if old && !person { if let Some(i) = about.or(last) { pages[i].0.put("etymology", s); continue } }
            if s.ends_with('?') || person { last = None; if !s.ends_with('?') { rest.push(s) } continue }
            let it = tokens.first().is_some_and(|t| ["it", "they", "its", "their"].contains(&t.as_str())); let found = if it { None } else { subject(&tokens, &known) };
            if let Some(f) = found.filter(|f| !past(&tokens[f.verb])) {
                let copula = ["is", "are", "means"].contains(&tokens[f.verb].as_str()); let said = &tokens[(f.verb + 1).min(tokens.len())..];
                let exact = if copula { kinds(said, &known) } else { None }; let class = if copula && ["a", "an", "the"].contains(&f.sign.as_str()) || !GENERAL.contains(&f.sign.as_str()) && copula { kind(said, &known) } else { None };
                let shaped = copula && said.first().is_some_and(|t| ARTICLES.contains(&t.as_str()) || ["everything", "somebody", "something", "anything", "whatever", "whoever"].contains(&t.as_str()));
                if f.new && !(shaped && f.sign != "no") { last = None; why.push(s); continue }
                let i = open(&mut pages, &f.word, f.new); if f.new { known.0.insert(f.word.clone(), f.word.clone()); } let page = &mut pages[i].0; if page.imports.is_empty() { page.imports = std::mem::take(&mut waiting) }
                if let Some(l) = &exact { let l = if f.sign == "no" { if l.contains(' ') { format!("!({l})") } else { format!("!{l}") } } else { l.clone() }; page.line = joined(&page.line, &l); }
                let defines = shaped && (exact.is_none() || page.meaning.is_empty()) && !["every", "no", "each", "any", "all"].contains(&f.sign.as_str()); about = Some(i); last = Some(i);
                if defines { page.meaning = vec![s]; if let Some(k) = class.filter(|k| page.line.is_empty() && *k != page.word) { page.line = k } }
                else { let place = other(&tokens[f.verb..], &known, &page.word); match place { Some(p) => page.put(&p, s), None => page.put(&f.word, s) } }
                continue
            }
            if let (true, Some(i)) = (it, last) { let page = &mut pages[i].0;
                if tokens.get(1).is_some_and(|t| ["is", "are"].contains(&t.as_str())) { if let Some(l) = kinds(&tokens[2..], &known) { page.line = joined(&page.line, &l) } }
                match other(&tokens[1..], &known, &page.word.clone()) { Some(p) => page.put(&p, s), None => { let w = page.word.clone(); page.put(&w, s) } } continue }
            last = None; why.push(s);
        }
        match about { Some(i) => { let reason = &mut pages[i].1; if !reason.is_empty() && !why.is_empty() { *reason += " " } *reason += &why.join(" ") } None => rest.extend(why) }
    }
    rest.extend(waiting.into_iter().flatten());
    pages.retain(|(p, _)| if p.meaning.is_empty() || !p.word.split('/').all(|w| !w.is_empty() && w.chars().all(|c| c.is_alphanumeric() || c == '-')) { rest.extend(p.blocks.iter().flat_map(|b| b.1.clone())); false } else { true });
    Reading { pages, rest }
}
fn other(tokens: &[String], known: &Known, word: &str) -> Option<String> {
    let find = |sure: bool| (0..tokens.len()).find_map(|i| known.at(&tokens[i..]).map(|w| w.0).filter(|w| w != word && (!sure || i > 0 && (ARTICLES.contains(&tokens[i - 1].as_str()) || LIMITS.contains(&tokens[i - 1].as_str()) || ["no", "other", "another", "its", "their", "and", "or", "two", "same"].contains(&tokens[i - 1].as_str())))));
    find(true).or_else(|| find(false))
}


fn main() {
    let text = std::io::read_to_string(std::io::stdin()).unwrap(); let paths: Vec<String> = std::env::args().skip(1).collect(); let reading = read(&text, &paths, &|_| None);
    for (page, why) in &reading.pages { println!("{}{}", page.write(), if why.is_empty() { String::new() } else { format!("\nwhy: {why}\n") }) }
    for s in reading.rest { println!("not read: {s}") }
}
