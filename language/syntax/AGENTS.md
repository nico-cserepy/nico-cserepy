Syntax is the set of rules that says in which order the parts of a text stand and which of them belong together.

# Etymology

*Syntax* goes back to a [Greek word](https://en.wiktionary.org/wiki/syntax) made of *syn*, which means *together*, and *taxis*, which means *arrangement*. The origin does not say what is arranged.

# Dictionary

In the dictionary, syntax is the [order of the words in a sentence](https://dictionary.cambridge.org/dictionary/english/syntax). It is also the [rules for writing a computer language](https://en.wiktionary.org/wiki/syntax). Both senses are meant here, because both are about order and grouping: what comes first, and what belongs together.

The nearest word is [grammar](/language/grammar). It also covers the forms of the words, which syntax leaves out.

# Usage

Other people use the word, or rules of this kind, for sentences, programs and addresses.

## Linguistics

Linguistics is the study of language. There, syntax is about how words form [phrases and sentences](https://en.wikipedia.org/wiki/Syntax). A phrase is a group of words that belong together.

## Rust

Rust is a programming language. In it, a sign such as the plus joins [two operands](https://doc.rust-lang.org/reference/expressions/operator-expr.html), which are the values that it works with.

## Address

The address of a web page can contain a path, whose parts are separated by slashes. Such a part [can be empty](https://www.rfc-editor.org/rfc/rfc3986.html), so two slashes may stand side by side. In this dictionary, a word has a path, too.

# Path

The example is the path `game/interrupt/earth-shock`. An [interrupt](/game/interrupt) is an action in a game that stops the spell of an [enemy](/game/enemy). [Earth Shock](https://zephras.com/forever/enUS/spell/8042) is a [spell](/game/spell) that can be used as an interrupt.

## Name

A [reader](/language/reader) takes each [name](/language/name) in the path as one whole, which is called a [token](/language/token). The hyphen in `earth-shock` joins two words into one name. So the path has three names, and two slashes stand between them.

## Parent and child

A slash separates a parent from its child. The parent is the folder on the left, and the child is the folder that lies in it. So `interrupt` is the child of `game` and the parent of `earth-shock`. It therefore matters on which side of a slash a name stands.

# Order

If the first two folders are swapped, the path is `interrupt/game/earth-shock`. The three names are still the same, but now `game` is the child of `interrupt`.

## Right syntax

The syntax of the new path is right, because a slash stands between every two names. But the path is missing here: no folder lies there. So the syntax alone does not show whether a path exists. The swap has not changed the names, only the way they hang together.

# Tree

A tree shows how the parts of a text hang together. In the tree of the example, `game` is at the top, `interrupt` is below it, and `earth-shock` is below `interrupt`.

## Abstract syntax

This order of the parents is the [abstract syntax](https://en.wikipedia.org/wiki/Abstract_syntax). It says which part belongs to which, but not with which signs or words this is written.

## Sentence

A sentence can express the same relation as the path. Its word order is a choice, and several sentences can share the one relation. So the same tree can be written in more than one way.

# Row

A written text is a row, in which one part follows another. Turning a tree into such a row is called [linearization](https://www.grammaticalframework.org/doc/tutorial/gf-tutorial.html).

## Slashes

In a path, the parent always comes first, and a slash follows it.

## English

English allows both orders. In “the interrupt Earth Shock”, the parent comes first. In “Earth Shock, an interrupt”, the child comes first. Whoever reads one of these rows has to find the tree again.

# Reading

Reading goes the opposite way, from the row back to the tree. This is called parsing.

## Double slash

In `game//earth-shock`, two slashes stand side by side, and the name between them is missing. In the address of a web page, an empty part is allowed. In a path of this dictionary, it is an error. If no name is missing, the reader gets the whole tree, but not yet a whole text.

# Folder

The folders give the tree and leave three things open.

## Relation

The folder `earth-shock` lies in `interrupt`. This shows that the two belong together, but not in what way.

## Siblings

Siblings are folders with the same parent. The tree does not say which of them comes first in the text.

## Language

The tree does not say in which language the text is written, either.

## Concrete syntax

What the text adds is the concrete syntax, which is everything that a reader sees on the page. A verb names the relation, as in “Earth Shock *is* an interrupt”. Headings divide the text, and a [link](/web/link) leads to another page. A `rust` block shows a line of Rust.

# Statement

```rust
progress + lockout
```

Such a line can be a [statement](/language/statement), which gives a word its value. This one calculates the lost time, which is what an interrupt costs an enemy who casts the same spell again and again. The line has a syntax, too.

## Plus

The plus has a left and a right side. On the left stands the progress, the part of the [cast](/game/cast) that is already over when the interrupt comes.

On the right stands the lockout, the time after the interrupt in which the enemy cannot cast any spell of the same school. A school is a group of spells, such as fire or frost.

## Error

In `progress +`, an operand is missing. This is an error, just like the missing name between two slashes. The slash itself can also stand in a line of Rust.

# Slash

The same sign has a different meaning in a path and in a line of Rust.

## Git

[Git](/git) is a program that records the versions of a folder. In its paths, the slash is the separator between the names.

## Division

In Rust, a slash between two numbers divides the first by the second.

## File name

A line of Rust can also be the name of a file. An ordinary slash would cut this name in two, so the full-width slash `／` takes its place.

## Rust block

In a `rust` block, the line has the ordinary slash, because nothing is cut there.
