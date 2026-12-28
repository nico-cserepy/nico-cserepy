An `AGENTS.md` is a file that tells an agent how to work in a folder, and here it counts only once the [principal](/agents/principal) has read it.

# Dictionary

In the dictionary, an agent is somebody who [acts for another](https://www.merriam-webster.com/dictionary/agent). It can also be a [program that does something for a human](https://en.wiktionary.org/wiki/agent), and such a program works with the files here. A spy is called an agent, too, and so is the cause of an effect. These two senses are not meant.

# Etymology

*Agent* goes back to the Latin [*agere*](https://en.wiktionary.org/wiki/agent), which means *to do*. Since the sixteenth century, the word has also stood for a [deputy](https://www.etymonline.com/word/agent), who acts for a principal.

# Usage

Other people use such files as well, and not all in the same way.

## AGENTS.md

The website of the format calls the file [a README for agents](https://agents.md). Its form is free, so everybody can choose the headings. [Many projects](https://agents.md) have one.

## Codex

Codex is a program in which an agent writes software. It reads the file in [every folder on the way down](https://learn.chatgpt.com/docs/agent-configuration/agents-md) to the place where it works. If two of the files disagree, the nearest one wins.

## Claude Code

Claude Code is a program of the same kind. It has [a file of its own](https://code.claude.com/docs/en/memory), which is called `CLAUDE.md`. An `AGENTS.md` can be used instead.

## This dictionary

Here each folder stands for one word. Its text is written from the names in the folder and from nothing else.

# Expression

The principal says in their own words what they want. The agent turns this wish into a changed name, because the text comes from the names. What has no name gets no text.

A private detail stays in the conversation, and so does the reason for a wish. Neither becomes a name.

# Folder

The example is the folder `game/interrupt`. An [interrupt](/game/interrupt) is an action in a fight that stops an enemy's spell. The path says where the word has its place, here among the words about games. In the folder lie the words that explain it, such as `kick`, `button` and `lockout`.

## Own text

A folder inside can have a text of its own. Then the text above has no heading for it. If it has none, the text above explains it. So the text of `game/interrupt` also says what `lockout/way-out` means.

## README

GitHub shows a README on the page of its folder. Here the README has no text of its own. It is only a link to the `AGENTS.md`, so both always say the same.

# Name

A name is a noun in small letters. Two nouns are joined by a hyphen, as in `earth-shock`.

## Last word

The last word of a path is something that people can see, count or do. So a path ends with `pillar` and not with `protection`.

## Empty file

At the end of each path lies an empty file, because Git does not record empty folders. The file shows that no further word follows.

# Scope

An agent that looks up a word takes the nearest folder with this name. First comes the folder beside the text, then one further up, and then any other. If there is no folder, the word has its ordinary sense.

## Two meanings

In a game, an interrupt stops a spell. In a computer, it makes the processor pause. The second meaning would get a folder of its own, `computer/interrupt`. A word gets a second folder only if it has a second meaning.

# Statement

```rust
progress + lockout
```

A statement is a line of Rust that gives a word its value. This one belongs to the lost time in `game/interrupt`. With a progress of 2.9 seconds and a lockout of 5.0 seconds, the result is 7.9. There is no file for the 7.9, because it is calculated.

## Number

```rust
5.0
```

A number alone is a line of Rust, too. This one is the lockout in seconds.

## Sign

Some signs, such as `*`, are not allowed in every file name. There the wide sign `＊` takes their place. The text shows the line in a `rust` block, with the ordinary sign.

# Source

A fact from outside cannot be calculated, so it needs a source. The address of the source stands in the folder as a path, and the text makes a link of it. For the lockout, for example, this is a [page about interrupts](https://warcraft.wiki.gg/wiki/Interrupt). An agent reads the source before the writer begins.

## Data file

If the source is a data file, its [hash](/git/hash) stands after the address. This is a number calculated from the content. With it, everybody can check that the content is still the same.

# Writer

The writer is an agent that sees all the folders, including those from open proposals. It does not see the conversation, so it knows only what the names say.

## Missing name

If a name is missing, a fact is missing in the text. The writer does not fill the gap with a guess.

## Unclear name

If a name is unclear, the writer puts it on a list. The list goes to the agent that asked for the text.

# Entry

An entry is what the dictionary says about one word. After the first sentence, every word has the same three headings in the same order: “Dictionary”, “Etymology” and “Usage”. So their names are in every folder that has a text. After these three, the text says what the word means for agents.

## Dictionary

This part gives the ordinary senses of the word and says which one is chosen here.

## Etymology

This part tells where the word comes from.

## Usage

This part shows how other people use the word. It has three examples from different fields, each with a link. If these people mean something else by the word, the text mentions it.

# Text

## First sentence

The first sentence is a definition. With it, a reader can say yes or no to the question whether a thing is what the word means. Its words are easy, except for the dictionary's own terms, such as “principal”.

## Example

The example is a typical case, and the text stays with it. For a general word, it is one that could stand in a dictionary entry. For a word about the dictionary itself, it is an existing folder, as `game/interrupt` is here. What the principal said in the conversation is never the example.

## Heading

Every name directly in the folder has its heading, unless it has a text of its own.

## Paragraph

A paragraph has at most sixty words.

# Link

Every address in the folder becomes a link in the text. The link lies on the words that the address supports, so a reader sees what can be checked there.

## Own page

Some words have a page of their own here, such as “principal”. The first use of such a word in a text is a link to its page. The link consists of a slash and the path of the folder, for example `agents/principal`. It is never a relative path, which would depend on where the text lies.

# Reader

The principal is the first reader. They read the whole text before the merge and say in their own words what they wish to change.

## Correction

Nobody corrects a text by hand. The agent changes a name, and a new writer writes the text again from the names.

# Proposal

A proposal is a pull request with the names and the text of a word. Its title is the path of the folder, such as `game/interrupt`, and its description contains the whole text. GitHub shows an old paragraph in red and a new one in green. Each attempt is a commit, which is one recorded version.

## Merge

The principal merges the proposal. From then on the text is valid, and the merge also publishes it.

## Other effect

An [effect](/agents/effect) is a step that needs the principal's yes. The merge approves the publication and no other effect. For any other, the agent needs a separate approval.

# Round

In each round of work, the agent reads all the pull requests before it changes any names. A closed proposal has been given up. All the open proposals are put together in one copy of the repository, so the agent sees how they fit together.

## Contradiction

If two texts contradict each other, the newer one is changed. The decision about this is the principal's.
