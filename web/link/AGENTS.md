A link is a word or a group of words in a text that opens an address when somebody chooses it.

# Dictionary

In the dictionary, a link is a hyperlink, as [Merriam-Webster](https://www.merriam-webster.com/dictionary/link) and [Wiktionary](https://en.wiktionary.org/wiki/link) say. This sense is chosen here. The nearest other sense is the address itself, the URL. A link is also [a ring of a chain](https://en.wiktionary.org/wiki/link), and this sense is not meant.

# Etymology

*Link* goes back to [a merger](https://en.wiktionary.org/wiki/link), in which a word from Old English and one from Old Norse became one. The old meaning is the ring of a chain.

# Usage

## HTML

HTML is the language in which web pages are written. Its standard describes the [hyperlink](https://html.spec.whatwg.org/multipage/links.html), which is the sense chosen here.

## YouTube

YouTube is a website for videos. It explains how to find the [transcript](https://support.google.com/youtube/answer/15930243) of a video, and it says that [captions can contain errors](https://support.google.com/youtube/answer/6373554). Both matter for a link to a passage in a video.

## GitHub

GitHub is a website for repositories. It describes [permanent links to files](https://docs.github.com/en/repositories/working-with-files/using-files/getting-permanent-links-to-files), and such a link contains a commit.

# URL

```rust
scheme && !host.is_empty() && !address.chars().any(|c| c.is_whitespace() || c.is_control())
```

A URL is the address that a link opens. The example is the entry on *link* in Wiktionary, with the address `https://en.wiktionary.org/wiki/link`. The line says yes to it, because it has the form of a URL. Whether a page can be found there, the line does not say.

The sign `!` means “not”, `&&` means “and” and `||` means “or”. So three things are needed: the scheme is right, the host is not empty, and the address contains no space and no control character. A control character is an invisible sign, such as a line break.

## Scheme

```rust
address.split_once("://").is_some_and(|(s, _)| s.starts_with(|c: char| c.is_ascii_alphabetic()) && s.chars().all(|c| c.is_ascii_alphanumeric() || "+-.".contains(c)))
```

The scheme is the part before the separator `://`, in the example `https`. It begins with an ASCII letter, which is one from A to Z, small or capital. After that, such letters, digits, the plus, the hyphen and the dot are allowed. If the separator is missing, the answer is no.

## Host

The host comes after the separator, in the example `en.wiktionary.org`. It ends before the path, the query or the fragment, whichever comes first. The path begins with `/`, the query with `?` and the fragment with `#`. In the example the path is `/wiki/link`, and there is no query and no fragment.

# Source

A link can show which source supports a claim. The agent opens the source first and verifies the claim there. For example, it opens the entry in Wiktionary before it writes that a link was once the ring of a chain.

## Inline word

The link lies on a word inside the sentence that needs the source. The agent avoids a bibliography, which is a list of sources in a separate place.

## Name

Sometimes the agent has only the name of a source. Then it looks up the address. A namesake is something else with the same name, so the agent also compares the author and the site.

## Ambiguity

If it is still unclear which source is meant, the agent reports this.

## Dead link

A dead link no longer leads to its page. The agent then searches for the source again.

# Reply

```rust
code || report || !bare
```

In a reply, an agent gives every link a name. It puts the link on words such as “the entry on *link*”. An address without a name is `bare`. The line says yes if there is no bare address, and also if the text is code or a report.

## Report

A report has the prefix for a PR, a pull request, at the start of the line. There the address may be bare.

# Commit

A commit is one recorded version in [Git](/git). If a source lies in a repository, the link contains the commit. So it leads to a fixed version, and everybody finds the text that the agent has read.

## Branch

A branch is a moving target, because it always stands for the newest commit. A link to it may show another text tomorrow, and this text may no longer support the claim.

## Symlink

A symlink is a file that contains only the path to another file.

# Transcript

A transcript is the written form of what is said in a video. If a source is a video on YouTube, the agent reads the transcript first. The title is not enough, because it does not show what is said.

## Exact second

Every use of a video has a link to the exact second of the passage. This is also true of a paraphrase, which repeats the content in other words.

## Speaker

A quotation gives the exact words of the speaker. A transcript can be wrong, so the agent listens to the passage if a word is uncertain.

## No transcript

If there is no transcript, the agent reports this and names an alternative.

# Timestamp

```rust
!(timed || quoted) || videos.iter().all(|url| url.split(['?', '&']).any(|part| part.starts_with("t=")))
```

A timestamp is the part of a video's address that names the second. For a passage at 1:15 it is `t=75`. The line of Rust looks at one line of a text and says no if a timestamp is missing there.

`timed` means that the line of text contains a time in minutes and seconds, and `quoted` that it contains a quotation. `videos` are its YouTube addresses, either of the watch page or as a short link.

If the line of text is timed or quoted, each of these addresses needs a part that begins with `t=`. The signs `?` and `&` separate the parts.

## Title only

A line that only names the title of a video is exempt. It refers to the whole video, so it needs no second.

## Empty value

The answer is also yes if nothing follows `t=`. This is a false pass, because such an address names no second.

## Blind spot

A paraphrase without a time is neither timed nor quoted, so the answer is yes even if the timestamp is missing. The agent has to notice this without the help of the line.

# Reader

```rust
sender != reader
```

Here the reader is no person but the app in which somebody reads the page. The sender is the app that the link comes from. The sign `!=` means “is not the same as”, so the line asks whether they are two different apps.

## Other app

If the answer is yes, the page may open in the foreground. For example, somebody chooses the link to Wiktionary in a mail program, and the browser comes to the front with the entry.

## Same app

If the answer is no, the page opens in the background. Somebody who chooses the link in the browser gets a background tab and keeps their place in the text.

## Agent

An agent opens a link only in the background, even if the sender is another app.

## Handler

The handler is the program that receives the chosen link and has it opened in the reader. Its installation is an [effect](/agents/effect), and so is each permission that it gets. Both need the approval of the [principal](/agents/principal).
