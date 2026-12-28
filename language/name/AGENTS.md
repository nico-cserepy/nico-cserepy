A name is a word that stands for one thing within its [scope](/language/scope), the area in which the word has this one meaning.

# Etymology

*Name* is an old word. In Old English, it was [*nama*](https://en.wiktionary.org/wiki/name).

# Dictionary

In the dictionary, a name can be a [reputation](https://dictionary.cambridge.org/dictionary/english/name), which is what others think of somebody. This sense is not meant. A name is also a [word that identifies something](https://en.wiktionary.org/wiki/name). This is the sense chosen here, with one addition: the word identifies the thing within a scope. What kind of thing it is remains open.

# Usage

Other people give names to things of very different kinds.

## Rust

Rust is a programming language. There a name refers to an [entity](https://doc.rust-lang.org/reference/names.html), which is a part of a program, such as a function. This is the sense chosen here, applied to programs.

## Graph

RDF is a standard for graphs, which show how things are connected. In it, a name can stand for [a whole graph](https://www.w3.org/TR/rdf11-concepts), and so for a group of connections. This is the same sense, but the thing is a group.

## Git

[Git](/git) is a program that records the versions of a folder. Its list of what is in a folder is called a tree, and the [file names](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects) stand there. Here the thing with the name is a file.

# Interrupt

The example is the word *interrupt*. In a [game](/game), an [interrupt](/game/interrupt) is an action that stops the [cast](/game/cast) of an [enemy](/game/enemy), which is the use of a [spell](/game/spell). The action needs a word before anybody can write about it.

## Choice of the word

An [agent](/agents) proposes a name for the action. The [principal](/agents/principal), for whom the agent acts, chooses the word. Here it is *interrupt*.

## Possible synonym

Another word is a possible synonym, a second name for the same thing. To find out, one asks whether it stands for the same action.

## Search phrase

*Spell-stop* is a search phrase. It describes what the action does, so it can help somebody who does not know the chosen word.

## Scope

A [reader](/language/reader) who meets *interrupt* in a text has to choose what it stands for there. The scope helps with this choice. In a text about games, the word stands for the action against the enemy's spell.

# Folder

In this dictionary, the interrupt has the folder `game/interrupt`. This is a path, and the name of each folder is one part of it.

## Prefix

The prefix is the part that comes first, here `game`. It shows that the word belongs to the games.

## Short name

The last part, `interrupt`, is the short name. It is the word that stands in a sentence, without the prefix.

## Search

An agent may know only the phrase *spell-stop*, which does not occur in the path `game/interrupt`. A language model is a program that has learned from many texts how words are used. With it, the agent can search by meaning and still find the folder.

# Graph

A graph is a set of points with links between them. The interrupt is such a point. One link leads to the cast, which the interrupt stops. Another leads to the lockout, which it starts. This is a time in which the enemy cannot use spells of the same kind.

## Group name

The links of the interrupt form a group, and `game/interrupt` is the name of this group. So one name is enough to speak of all of them together.

# File

What the folder says about its word stands as a text in a file. This file is called `AGENTS.md`. The first part of the name says that the text is for agents. The ending `md` stands for Markdown, a simple way to mark headings and links.

## Same name

The text about the [fight](/game/fight) and the text about the interrupt are both in a file with this name. So the file name alone does not say which text is meant.

## Parent folder

The parent folder is the one in which the file lies. Together with it, the path is clear: `game/fight/AGENTS.md` is one text, and `game/interrupt/AGENTS.md` is the other.

# Git

Git stores the name of a file and its content in two different places.

## Tree

The tree of the folder `game/interrupt` contains the file name `AGENTS.md`.

## Blob

A blob is the form in which Git stores the content of a file. It contains the text about the interrupt, but not the name of the file.

## Second path

If the same text also lies at a second path, its blob has the same [hash](/git/hash), a number calculated from the content. So one content can have two paths. One path can also have two contents, one after the other.

# Commit

This happens when a text is changed. A [commit](/git/commit) is one recorded version of the whole folder. In an earlier commit, the old text lies at `game/interrupt/AGENTS.md`. In a later one, the new text lies at the same path. The name has stayed, so it does not say which of the two texts is meant.

## Address

The commit and the path together are an address for one exact text. With the earlier commit, the path leads to the old text, and with the later one, it leads to the new text.

## Content hash

The hash of the content can serve as an address, too, and it needs no path. A text with the same hash is a possible match for the one that is sought.

## Collision

The match is only possible and not certain, because there can be a collision. That means that two different contents have the same hash.
