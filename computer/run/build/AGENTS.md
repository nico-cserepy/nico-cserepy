A build is the work that translates [statements](/language/statement), which are lines of Rust, into a program.

# Etymology

*Build* goes back to the Old English [*byldan*](https://en.wiktionary.org/wiki/build), a word that has to do with a house. What is built here is no house.

# Dictionary

In the dictionary, a build can be the [compilation of software](https://en.wiktionary.org/wiki/build), and this is the sense chosen here. The first sentence says what it means in this text: the work is a translation, statements go in, and a program comes out.

A build can also be the way in which a [body is constructed](https://dictionary.cambridge.org/dictionary/english/build). This sense is not meant.

Two words are near. A [run](/computer/run) is the execution of a program and not its making. A compiler is the tool that translates, and not the work itself.

# Usage

Other people use the word as well, and what comes out is not always a program.

## Docker

For Docker, a build makes an [image](https://docs.docker.com/build), a package in which a program lies ready to start. This is wider than the sense here, because a package is more than a translation.

## Cargo

Cargo is a tool for the programming language Rust. Its command `cargo build` does the [compilation](https://doc.rust-lang.org/cargo/commands/cargo-build.html). This is the sense chosen here.

## Game

In a [game](/game), a build is the [skills and the equipment](https://wiki.guildwars2.com/wiki/Build) that are chosen for a character. This is another meaning, because nothing is translated. Here something is, and it stands in a text.

# Compiler

The example is the [check](/agents/check), a row of questions with the answer yes or no. Each question is a [statement](/language/statement) of a single line. The build turns all of them into one program.

The build is itself a program in Rust. All the `rust` blocks of this text belong to it, in the order in which they stand here.

## Command

```sh
awk '/^```/ { inside = ($0 == "```rust"); next } inside' computer/run/build/AGENTS.md | rustc -o build - && ./build agents/check
```

The command is given in the root of the [repository](/git/repository), which is its topmost folder. `awk` takes the `rust` blocks out of this text in their order. `rustc`, the compiler for Rust, makes the program `build` from them. This does not start by itself, so the last part starts it and names the folder `agents/check`.

Two things are required: `rustc` and its target for WebAssembly, a format for small programs that run inside another one. The result is such a small program, called a module. For the check, it contains nine questions.

## Reading

```rust
use std::{fs, io::Write, path::Path, process::{Command, Stdio}};
fn main() {
    let folder = std::env::args().nth(1).unwrap();
    let root = Path::new(&folder);
    let text = fs::read_to_string(root.join("AGENTS.md")).unwrap();
```

The first line lists the tools that the program takes from Rust's own library. `main` is where it begins. `folder` is the path from the command, here `agents/check`, and `text` is the content of the `AGENTS.md` in it. If something is missing, `unwrap` stops the build. Each build covers one folder only.

## Collecting

```rust
    let mut source = String::from(MODULE);
    let mut count = 0;
    for part in text.split("\n# ").skip(1) {
        let name = part.lines().next().unwrap().to_ascii_lowercase().replace(' ', "-");
        for block in part.split("\n```rust\n").skip(1) {
            let (line, _) = block.split_once("\n```").unwrap();
```

`source` is the Rust text of the future module. It begins with `MODULE`, a piece that is always the same. `count` is the number of questions found so far.

The text is cut at every heading of the highest level. `name` is the heading in small letters, with hyphens in place of spaces. Below each heading, the program looks for `rust` blocks, and `line` is what stands in such a block.

## Comparing

```rust
            assert!(!line.contains('\n'));
            let wide: String = line.chars().map(|c| match c {
                '/'|'*'|'<'|'>'|'|'|':'|'?'|'"'|'\\' => char::from_u32(c as u32 + 0xfee0).unwrap(),
                _ => c
            }).collect();
            assert!(root.join(&name).join(wide).is_file(), "{}: {}", name, line);
```

`assert!` stops the build if its condition is not true. The first condition is that the question has only one line. The second is that the folder holds the same line, as a file that lies directly in the folder of the heading.

Nine signs are not allowed in every file name. So the program looks for their wide forms, for example `＜` in place of `<`. If the file is missing, the build shows the heading and the line.

## Joining

```rust
            source.push_str(&format!("if !({line}) {{ failed.push({name:?}); }}\n"));
            count += 1;
        }
    }
    assert!(count > 0);
    source.push_str("failed.join(\"\\n\") + \"\\0\" }");
```

Each question becomes a condition: if the answer is no, the heading goes on the list `failed`. All the conditions stand in the same function, a part of a program that gives back a value. If no question was found, the build stops. The last line completes the function, which gives back the list.

## Questions

Two of the nine questions concern the entry and its sources. One asks for the three [names](/language/name) that every entry has: `etymology`, `dictionary` and `usage`. The other uses the function `linked`, which is explained under “Source”.

The build is done by hand, and only accepted questions belong in it. The program does not notice whether a question has been accepted. This is the responsibility of the [reader](/language/reader).

Now the source is complete, but it is still a text.

# Target

A statement does not say which machine calculates it. The build settles this, and the kind of machine that it chooses is the target.

```rust
    let mut compiler = Command::new("rustc")
        .args(["--target", "wasm32-unknown-unknown", "--crate-type=cdylib", "-O", "-Cstrip=symbols", "-o", "run.wasm", "-"])
        .stdin(Stdio::piped()).spawn().unwrap();
    compiler.stdin.take().unwrap().write_all(source.as_bytes()).unwrap();
    assert!(compiler.wait().unwrap().success());
}
```

These lines start `rustc` a second time, now for the module. `wasm32-unknown-unknown` is the target, WebAssembly without an operating system. `cdylib` means that another program can call the functions. `-O` makes the module faster, and `strip` leaves out what is not needed. The result is the file `run.wasm`.

The single hyphen at the end means that `rustc` reads no file. The program hands it the source directly and waits. If `rustc` reports an error, the build stops.

## Now and later

Now the build makes a module from a text. Later it is to work with tables of numbers, too. Then it will make a shader, which is a program for a [graphics card](/computer/graphics-card).

## Without import

The module imports nothing, so it has no access to files, the network or the clock. All it knows is its [input](/computer/input). Somebody runs it by hand and has to put this input in a place where the module can find it.

# Memory

This place is the [memory](/computer/memory) of the module, where it keeps the values that it works with.

```rust
const MODULE: &str = r##"
use std::collections::BTreeSet;
#[no_mangle]
pub fn reserve(size: usize) -> *mut u8 {
    vec![0; size].leak().as_mut_ptr()
}
```

With the first line begins `MODULE`, the piece that is the same in every module. It is a string, which means a text inside the program. It goes on through all the following sections, and its closing sign stands at the end of “Text”.

`reserve` keeps a place free for the input and gives back its address. `size` is the number of bytes, the small units of data. `no_mangle` keeps the name of the function unchanged, so that it can be called from outside.

```rust
#[no_mangle]
pub unsafe fn run(start: *const u8, size: usize) -> *mut u8 {
    let bytes = std::slice::from_raw_parts(start, size);
    ask(std::str::from_utf8(bytes).unwrap()).into_bytes().leak().as_mut_ptr()
}
```

`run` reads the input from its address and passes it on to `ask`, the function with the questions. Then it gives back the address of the answer.

## Answer

The answer consists of the headings of the failed questions, with a line break between them. A zero byte marks the end. If no question has failed, the answer is only this zero byte.

## Instance

An instance is one loaded copy of the module. `leak` means that a reserved place is not given back. Each instance is used for one folder only, and the next folder gets a new one.

The questions also use functions that Rust itself does not have, so the module has to bring them along.

# Sentence

The first of these functions work on sentences and paragraphs.

```rust
fn normal(s: &str) -> String {
    s.to_ascii_lowercase().replace(['`', '*'], "").replace('-', " ")
}
fn mentions(sentence: &str, word: &str) -> bool {
    let s = normal(sentence);
    let w = normal(word);
    s.split(|c: char| !c.is_alphanumeric() && c != ' ').any(|p| format!(" {p} ").contains(&format!(" {w} ")))
}
```

`normal` makes all letters small, removes the backtick and the asterisk, and turns a hyphen into a space. `mentions` asks whether a sentence contains a word. It cuts the sentence at every sign that is not a letter, a digit or a space. In one of the pieces, the word has to stand as a whole.

The example is the word [interrupt](/game/interrupt). “An interrupt is an action” contains it, so the answer is yes. The word “interrupted” would not be enough.

```rust
fn longest(paragraphs: impl Iterator<Item=usize>) -> usize {
    paragraphs.max().unwrap_or(0)
}
```

`longest` gets the number of words in each paragraph and gives back the largest. If there is no paragraph, it gives back 0.

These functions look only at the text. The folder has paths, and they need functions of their own.

# Path

```rust
fn portable(paths: &[&str]) -> bool {
    paths.iter().flat_map(|p| p.split('/')).all(|p| {
        let stem = p.split('.').next().unwrap().to_ascii_lowercase();
        !matches!(stem.as_str(), "aux" | "con" | "nul" | "prn")
            && !["com","lpt"].iter().any(|x| stem.strip_prefix(*x).is_some_and(|s| s.chars().count()==1 && "0123456789¹²³".contains(s)))
            && p.len() <= 255 && !p.ends_with([' ', '.'])
            && !p.contains(|c: char| c.is_control() || "*<>|:?\"\\".contains(c))
    })
}
```

`portable` asks whether a path can be stored on different systems. It looks at every part between the slashes. `stem` is what stands before the first dot of the part.

## Device name

Some systems keep certain names for devices. These are `aux`, `con`, `nul` and `prn`, and also `com` and `lpt` with one digit. A superscript digit, such as `²`, counts as well.

## Length and signs

A part may have at most 255 bytes and may not end with a space or a dot. Control characters, which are invisible signs, are refused, and so are eight visible signs, such as `*` and `?`.

The function knows only the rules that are listed in it. So its yes is no guarantee that every system accepts the path.

## Empty file

```rust
fn empty(files: &[&str]) -> bool {
    files.iter().all(|size| *size == "0")
}
```

`empty` gets the sizes of the files, and each of them has to be 0. A file without content gives nothing private away, but the text could.

# Privacy

```rust
fn mail(text: &str) -> bool {
    text.match_indices('@').any(|(i, _)| {
        let host = text[i+1..].split(|c: char| !c.is_alphanumeric() && !".-".contains(c)).next().unwrap();
        text[..i].ends_with(|c: char| c.is_alphanumeric() || "._+-".contains(c))
            && host.trim_end_matches('.').split_once('.').is_some_and(|(a,b)| !a.is_empty() && !b.is_empty())
    })
}
```

`mail` looks for an e-mail address. It stops at every `@` and looks at both sides. Directly before the sign there has to be a letter, a digit or one of four other signs. Behind it there has to be a host, such as the name of a website, with a dot in the middle.

## Dictionary links

```rust
fn local(text: &str) -> bool {
    let mut scan = String::new();
    for (i, piece) in text.split("](").enumerate() {
        if i > 0 {
            scan.push_str("](");
            if let Some((path, _)) = piece.split_once(')') {
                let mut parts = path.split('/');
                let roots = ["agents", "computer", "game", "git", "language", "mathematics", "web"];
                if parts.next() == Some("") && parts.next().is_some_and(|r| roots.contains(&r))
                    && parts.all(|p| !p.is_empty() && p.bytes().all(|c| c.is_ascii_lowercase() || c == b'-')) {
                    scan.push('.');
                }
            }
        }
        scan.push_str(piece);
    }
```

`local` looks for a path that leads to a place on somebody's own computer. A [link](/web/link) to a word of this dictionary looks similar, because it also begins with a slash. So the first half of the function finds these links by their form in Markdown, the way in which the text is written.

Such a link begins with one of seven known roots, such as `game`. Its other parts have only small letters and hyphens. In the copy `scan`, the function puts a dot before it, and the second half no longer takes it for a path on a computer.

## Computer paths

```rust
    scan.split(|c: char| c.is_whitespace() || "`'\"(=<".contains(c)).any(|p| {
        p.strip_prefix('~').is_some_and(|s| s.starts_with('/')) || p.starts_with("file:") && p.contains('/')
            || p.starts_with(|c: char| c.is_ascii_alphabetic()) && matches!(p.as_bytes().get(1..3), Some([b':', b'/' | b'\\']))
            || p.starts_with('/') && (p[1..].contains('/') || p[1..].starts_with(char::is_alphanumeric))
            || p.starts_with("\\\\") && p[2..].split_once('\\').is_some_and(|(host,share)| !host.is_empty() && !share.is_empty())
    })
}
```

The second half cuts the copy at spaces and at some signs. Then it compares every piece with five forms: a home folder with `~`, an address with `file:`, a drive letter, a path that begins with a slash, and a folder shared in a network.

| In the text | Result |
|---|---|
| a link to the [principal](/agents/principal) | pass |
| the path of a home folder | refusal |
| a path with a drive letter | refusal |
| the path of a temporary folder | refusal |

## Limits

What the function finds is only a possible match, so a harmless passage can be refused as well. In the other direction, it can miss a path.

Two things are left to the reader: the targets of the links and the message of the [commit](/git/commit), the recorded version. The next function only asks whether a link is there at all.

# Source

A source is an address on the web that supports a sentence. In the folder it is a path, and in the text it has to be a [link](/web/link).

```rust
fn ordinary(s: &str) -> String {
    s.chars().map(|c| {
        (c as u32).checked_sub(0xfee0).and_then(char::from_u32)
            .filter(|x| "/*<>|:?\"\\".contains(*x)).unwrap_or(c)
    }).collect()
}
```

`ordinary` turns wide signs back into ordinary ones. In a path, the colon and the question mark of an address are wide. In the link they are ordinary, so the two can be compared only after this step.

```rust
fn linked(paths: &[&str], text: &str) -> bool {
    paths[1..].iter().all(|path| {
        let mut parts = path.split('/').skip_while(|p| {
            *p == "README.md" || !p.rsplit_once('.').is_some_and(|(host, end)| {
                end.len() >= 2 && end.bytes().all(|c| c.is_ascii_lowercase())
                    && host.bytes().all(|c| c.is_ascii_alphanumeric() || b".-".contains(&c))
            })
        }).collect::<Vec<_>>();
        if parts.is_empty() { return true; }
        if parts.last().is_some_and(|s| s.len() == 64 && s.bytes().all(|c| c.is_ascii_hexdigit())) { parts.pop(); }
        let url = format!("](https://{}", ordinary(&parts.join("/")));
        text.split(&url).skip(1).any(|s| s.starts_with(')') || s.starts_with("/)") || s.starts_with('#'))
    })
}
```

`linked` asks whether every source in the folder has its link. In each path, it skips all parts before the host. It recognises the host by a dot and an ending of small letters. `README.md` has this form, too, and is left out. A path without a host names no source, so there is nothing to look for.

If the path ends with the [hash](/git/hash) of a file, a number calculated from its content, this is omitted. The rest is the address. It has to stand in the text as an inline link, which lies on words of a sentence. A slash or a `#` may follow the address.

## Same host

A link to a different [page](/web/page) of the same host is not enough. Whether the right page really supports the sentence is for the reader to judge.

Other paths contain no address but a line of Rust.

# Statement

```rust
fn statement(path: &str, blocks: &BTreeSet<String>) -> Option<String> {
    let mut parts = path.split('/').enumerate().peekable();
    while let Some((depth, part)) = parts.next() {
        let mut pieces = part.split('.');
        let first = pieces.next().unwrap();
        let digits = |s: &str| !s.is_empty() && s.bytes().all(|c| c.is_ascii_digit());
        if first.starts_with(|c: char| c.is_ascii_lowercase())
            && first.bytes().all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            && pieces.all(digits) { continue; }
        if part.rsplit_once('.').is_some_and(|(host, end)| end.len() >= 2 && end.bytes().all(|c| c.is_ascii_lowercase())
            && host.bytes().all(|c| c.is_ascii_alphanumeric() || b".-".contains(&c))) { return None; }
```

`statement` finds the line of Rust in a path. It goes through the parts from left to right and passes over every ordinary name. Such a name begins with a small letter and has only small letters, digits and hyphens. A dot with digits may follow.

If the function meets a host, the path is a source and contains no statement.

## Number

```rust
        if parts.peek().is_none() {
            if depth > 0 && part.len() == 64 && part.bytes().all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase()) { return None; }
            if depth > 1 && !blocks.contains(part) && part.strip_prefix('-').unwrap_or(part).split_once('.').is_some_and(|(a,b)|
                digits(a) && (a == "0" || !a.starts_with('0')) && digits(b) && (b == "0" || !b.ends_with('0'))) { return None; }
        }
```

These lines hold only for the last part of a path. A hash is no statement. A number such as `5.0` is one if it lies directly in the folder of a heading. If it lies deeper, it is an input. Then it counts as a statement only if the text shows it in a block.

## Result

```rust
        return Some(ordinary(part));
    }
    None
}
```

Any other part is the statement, and the function gives it back with ordinary signs. If the path has only ordinary names, it gives back nothing.

All these functions wait for the paths and the text of a folder, which have to be brought into the module.

# Folder

The example is the folder `game/interrupt`, which explains the [interrupt](/game/interrupt). An [agent](/agents) prepares the input from it before it calls the module.

## Input

The input is a text in UTF-8, an [encoding](/computer/encoding) that says which bytes stand for which characters. First comes the path of the folder and a zero byte. Then come the files, each with its size, a tab and its path, and with a zero byte between two files. After two zero bytes follows the text.

```rust
fn ask(input: &str) -> String {
    let (folder, rest) = input.split_once('\0').unwrap();
    let word = folder.rsplit('/').next().unwrap();
    let (list, text) = rest.split_once("\0\0").unwrap();
    let rows: Vec<_> = list.split('\0').map(|row| row.split_once('\t').unwrap()).collect();
```

`ask` is the function that `run` has called. It takes the input apart at the zero bytes. `word` is the last part of the path, here `interrupt`. `rows` holds the size and the path of each file.

## Names

```rust
    let children: Vec<_> = rows.iter().filter_map(|(_,p)| p.strip_suffix("AGENTS.md").filter(|p| p.ends_with('/'))).collect();
    let mut names = BTreeSet::new();
    let mut paths = vec![folder];
    let mut files = Vec::new();
    for (size, path) in rows {
        if path == "AGENTS.md" || children.iter().any(|d| path.starts_with(d)) { continue; }
        names.insert(path.split('/').next().unwrap().to_owned());
        paths.push(path);
        files.push(size);
    }
    let (paths, files) = (paths.as_slice(), files.as_slice());
```

`children` are the folders inside that have a text of their own. Their files are left out, and so is the text of the folder itself. For every other file, the first part of the path is a [name](/language/name), and `names` keeps each name once. The paths go into `paths`, after the folder itself, and the sizes into `files`.

## README

GitHub shows a README on the page of its folder. It can be a symbolic link, a file that only points to another one. The input contains no target of such a link, only size and path. So the module cannot see where it leads, and the agent has to look before the call.

If the target is the `AGENTS.md`, the agent omits the `README.md` from the input. If it is another file, the agent includes it. A README with a content of its own is included, too, and then the check fails.

Now the module knows the folder, but the text is still in one piece.

# Text

```rust
    let mut headings = Vec::new();
    let mut blocks = Vec::new();
    let mut prose = String::new();
    let mut fence = None;
    for line in text.lines() {
        if line.starts_with("```") {
            fence = if fence.is_some() { None } else { Some(line == "```rust") };
        } else if fence == Some(true) {
            blocks.push((headings.last().cloned().unwrap_or_default(), line.to_owned()));
        } else if fence.is_none() {
            if let Some(h) = line.strip_prefix("# ") { headings.push(h.to_ascii_lowercase().replace(' ', "-")); }
            prose.push_str(line);
            prose.push('\n');
        }
    }
```

This part of `ask` goes through the text line by line. `fence` says whether the line stands in a block. A line in a `rust` block goes into `blocks`, together with the heading above it. Lines in other blocks are ignored. Everything else is `prose`, and each heading of the highest level also goes into `headings`.

## Line pairs

```rust
    headings.sort();
    let names: Vec<_> = names.into_iter().collect();
    let shown = blocks.iter().map(|(_, s)| s.clone()).collect();
    let mut lines: Vec<_> = paths[1..].iter().filter_map(|p| {
        statement(p, &shown).map(|s| (p.split('/').next().unwrap().to_owned(), s))
    }).collect();
    lines.sort();
    blocks.sort();
```

`lines` holds the statements of the folder, and `blocks` holds those of the text. Each entry is a pair of a heading and a line. So a line has to stand below the right heading, and a line that occurs twice in the folder has to be shown twice.

Both lists are sorted, so the check does not notice a wrong order. The folder of this text therefore numbers its lines. The numbers show the reader the right order.

`names` and `headings` are sorted as well, so they can be compared. The question about the entry looks for its three names in `names`.

## Paragraph

```rust
    let paragraphs = prose.split("\n\n").map(|p| p.lines().filter(|l| !l.starts_with('#')).map(|l| l.split_whitespace().count()).sum::<usize>());
    let first = text.lines().next().unwrap_or("");
    let sentence = first.split(". ").next().unwrap().split(['!', '?']).next().unwrap();
```

An empty line separates two paragraphs, and `paragraphs` holds the number of words in each. A heading is not counted, even if the paragraph follows directly after it. `sentence` is the first sentence of the text. It ends at a full stop with a space, at an exclamation mark or at a question mark.

## End

```rust
    let mut failed = Vec::new();
"##;
```

`failed` is the list of failed questions, which is still empty here. The second line is the closing sign of `MODULE`. At this place, the build adds the conditions from “Compiler”, and they fill the list.

## Example

Suppose the heading “Kick” is removed from the text of `game/interrupt`, while the name `kick` in the folder is unchanged. Then `names` contains `kick`, and `headings` does not. The question under “Agreement” is answered with no, and the module gives back `agreement`.
