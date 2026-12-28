A check is an inspection of a [proposal](/agents/proposal) with nine questions, and each of them is answered with yes or no.

# Etymology

*Check* comes from chess. The word goes back to the Persian [*shah*](https://en.wiktionary.org/wiki/check), which means *king*. Today a check can have nothing to do with a king.

# Dictionary

In the dictionary, a check can be an [inspection](https://en.wiktionary.org/wiki/check). This is the sense chosen here, and the first sentence narrows it down: a proposal is inspected, and nine questions are asked about it. A check can also be a [stop](https://dictionary.cambridge.org/dictionary/english/check), which is not meant.

The word with the nearest sense is *approval*. But whoever inspects something has not accepted it yet. A related word is [*test*](/computer/test). A test is about one case and has an expected answer.

# Usage

Other people inspect other things, and in one field the word has kept its king.

## Chess

In chess, a check is an [attack on the king](https://handbook.fide.com/chapter/E012023). This is another meaning, because nothing is inspected.

## Cargo

Cargo is a tool for the programming language Rust. Its check looks for [errors](https://doc.rust-lang.org/cargo/commands/cargo-check.html) in a program. This is an inspection, as it is here.

## Git

[Git](/git) is a program that records versions. Its check looks for [mistakes in the whitespace](https://git-scm.com/docs/git-diff) of a diff. A diff shows what has changed, and whitespace is the empty space between the visible signs. This is an inspection, too, and only the thing that is inspected is different.

# Proposal

A proposal is a complete [page](/web/page) about one word that an [agent](/agents) offers to its [principal](/agents/principal). The word has a folder. The [names](/language/name) in the folder say what there is to know about the word, and the text puts them into sentences.

## Questions

The check of a proposal is a [run](/computer/run), a computation that gives everybody the same answer. It asks the nine questions from the folder `agents/check`. Each of them is a [statement](/language/statement), a line of Rust, and its value is yes or no. The check only compares and changes nothing.

## Manual run

The run is started by hand. The agent decides about it, and it comes before a [reader](/language/reader) gets the proposal.

## Example

The example is the folder `game/interrupt`. An [interrupt](/game/interrupt) is an action in a [game](/game) with which a [hero](/game/hero) stops the [spell](/game/spell) of an [enemy](/game/enemy). One name in the folder is `kick`, and a kick is one kind of interrupt.

The entry is complete. In a copy of it, the heading for the kick is removed from the text, but the name `kick` stays in the folder unchanged. Now one of the nine questions, `agreement`, is answered with no.

## No

A no stops the proposal before it reaches the reader. The check gives the headings of the questions that have failed. In the example, this is only `agreement`.

## Yes

If every answer is yes, the reader can begin. They examine the meaning, which the check leaves open. So a yes is no approval. What it does say depends on the nine questions, and the one that failed in the example comes first.

# Agreement

```rust
names == headings
```

The line asks whether the folder and the text have the same parts. The sign `==` means “is equal to”. `names` are the names at the top level of the folder, and `headings` are the headings at the top level of the text. A name with a text of its own is not counted.

In the example, `names` still contains `kick`, but `headings` no longer does. So the answer is no.

## Spelling

A heading begins with a capital and can contain a space. A name has a small letter and a hyphen instead. The comparison treats both spellings as equal. So the heading “Lost time” agrees with the name `lost-time`, which stands for the time that the enemy loses.

If a part is missing in the folder and in the text alike, the two still agree.

# Entry

```rust
["dictionary", "etymology", "usage"].iter().all(|n| names.iter().any(|s| s == *n))
```

The line asks whether three names stand at the top level of the folder. The [etymology](/language/etymology) says where the word comes from, the dictionary says what it means today, and the usage shows how others use it. `all` means that none of the three may be missing.

In the text, their headings come directly after the first sentence.

# Definition

```rust
mentions(sentence, word)
```

The first sentence is the definition, and the line asks whether it mentions the word. `sentence` is this first sentence, and `word` is the name of the folder. For `game/interrupt`, the word is `interrupt`. The text there begins with “An interrupt is”, so the answer is yes.

The line looks at no other sentence.

# Length

```rust
longest(paragraphs) <= 60
```

This line looks at all the paragraphs. `paragraphs` holds the number of words in each of them, and `longest` takes the largest number. The sign `<=` means “at most”. So a single paragraph with more than sixty words is enough for a no.

Code does not count as words, and another line is responsible for it.

# Statement

```rust
lines == blocks
```

The line asks whether the folder and the text contain the same statements. `lines` are the statements in the file names, each under a name at the top level. `blocks` are the `rust` blocks in the text, each under a heading at the top level. If two statements have swapped their headings, the answer is no.

## Wide sign

In a file name, a wide sign such as `＊` takes the place of an ordinary one. In the block, the ordinary sign `*` stands again. The comparison treats the two as the same.

## Order and number

The order of the statements under one heading is not checked. The number of lines in a block does count, so a statement that stands there twice is noticed.

Some names are not statements and still have to appear in the text.

# Source

```rust
linked(paths, text)
```

Such a name is the address of a source, which is a page that supports a fact. The line asks whether each address in `paths` has a [link](/web/link) in `text`. This has to be an inline link. In Markdown, the form in which the text is written, its address stands in round brackets directly after the linked words.

## Address

The full path of the address counts. If the link leads to a different page on the same host, which means on the same website, the answer is no.

## Hash

The address can be followed by a [hash](/git/hash), a number that is calculated from the content of the source. It is left out of the comparison.

## Support

The line sees only that the link is there. Whether the source supports the sentence is for the reader to find out. Nor does the line notice an address that should not be in the text at all.

# Privacy

```rust
!mail(text) && !local(text)
```

This line looks for such addresses. `mail` searches the text for the pattern of an e-mail address, and `local` for the pattern of a path on somebody's own computer. The sign `!` means “not”, and `&&` means “and”. So the answer is yes only if neither is found.

A match is only a possible one. It has the form of a private address, but it need not be one.

## Example

| In the text | Answer |
| --- | --- |
| a link to the word `agents/principal` | yes |
| a path in a home folder, where a person keeps their files | no |
| a path that begins with a drive letter | no |
| a path in a temporary folder | no |

## Link

A link to a word of this dictionary looks like a path on a computer, but it is exempt. It has to be a Markdown link in small letters, and its path has to begin with a known top folder. These are `agents`, `computer`, `game`, `git`, `language`, `mathematics` and `web`.

## Reader

The line can miss an address, so the reader looks for one as well. They also go through the targets of the links, the names and the messages of the [commits](/git/commit), which are the recorded versions. In the files of the folder, there should be nothing to find.

# Content

```rust
empty(files)
```

The line asks whether the files are empty. `files` are all the files in the folder except the text. If one of them has any content, the answer is no.

## Input

The [input](/computer/input) is what the check receives. The agent prepares it before the run and decides about one file in particular, the README.

## README

GitHub is a website for projects, and it shows the README on the page of a folder. The README can be a symbolic link, a file that only leads to another one. If its target is the `AGENTS.md`, the agent leaves it out of the input. If it has another target, it is included.

A README with content of its own is included, too, and then the answer is no. After a yes, everything that the folder says outside the text stands in its paths.

# Portability

```rust
portable(paths)
```

A path leads through folders to a file, and the line asks whether other computers can store it, too. It compares every part of every path with a list of rules. The rules stand in the text about the [build](/computer/run/build), the work that turns the lines of Rust into a program.

## Limit

The line knows only these rules. A yes means that no part of a path breaks one of them. It does not mean that every computer accepts every path.
