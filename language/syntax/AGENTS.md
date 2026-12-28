The syntax of a language is the set of rules that says how its words and signs are put together, for example in a sentence or a path.

# Dictionary

In the dictionary, syntax is about the [order of the words in a sentence](https://dictionary.cambridge.org/dictionary/english/syntax). A [computer language](https://en.wiktionary.org/wiki/syntax) has a syntax, too. Here the word covers both, and also the paths of this dictionary. The [grammar](/language/grammar) is more than the syntax, because it also includes the forms of the words, such as *enter* and *enters*.

# Etymology

*Syntax* goes back to [two Greek words](https://en.wiktionary.org/wiki/syntax): *syn* means *together*, and *taxis* means *arrangement*.

# Usage

Other people use the word for other languages, and their rules are not always the same as here.

## Linguistics

In linguistics, syntax is the study of how words form [phrases and sentences](https://en.wikipedia.org/wiki/Syntax). There the word can mean the field of research and not only the rules.

## Rust

Rust is a programming language. Its syntax says which [operands](https://doc.rust-lang.org/reference/expressions/operator-expr.html) belong to a sign such as `+`. An operand is a value that the sign works with.

## Address

The address of a website can contain a path as well. Its syntax allows an [empty segment](https://www.rfc-editor.org/rfc/rfc3986.html), so two slashes may stand side by side. In a path of this dictionary, they may not.

# Path

The example is the path `game/interrupt/earth-shock`. It leads from the games to the [interrupt](/game/interrupt) and on to Earth Shock, [a spell](https://zephras.com/forever/enUS/spell/8042). Its syntax has only two signs, the slash and the hyphen.

## Slash and hyphen

A slash stands between a parent and its child: `interrupt` is the parent, and `earth-shock` is the child in it. A hyphen joins two words into one [name](/language/name). So a [reader](/language/reader) takes `earth-shock` as a single [token](/language/token) and does not look for a folder `shock` in a folder `earth`.

# Slash

The same sign can have different meanings in different languages. In a path, [Git](/git) reads the slash as a separator between two names. In a line of Rust, it stands between two numbers and divides the first by the second.

## Full width

A file name cannot contain a slash, because the slash would separate two names. If a line of Rust with a division is the name of a file, the wide sign `／` takes its place. The `rust` block in the text shows the ordinary sign `/`.

# Tree

The folders form a tree. `game` is the parent of `interrupt`, and `interrupt` is the parent of `earth-shock`. Such a tree is an [abstract syntax](https://en.wikipedia.org/wiki/Abstract_syntax): it shows how the parts belong together, but not how they are written down. The order from parent to child is fixed. The order of the words in a sentence about them is still open.

# Row

A text is a row of signs, so a tree has to be brought into a row before anybody can write it down. This step is called [linearization](https://www.grammaticalframework.org/doc/tutorial/gf-tutorial.html). One tree can lead to several rows.

## Path and English

In a path, the parent always comes first, and a slash follows it. English allows both orders. In *the interrupt Earth Shock*, the parent comes first. In *Earth Shock, an interrupt*, it is the child.

# Folder

The folders give only the tree. The text adds the concrete syntax, which is the form that people see: the headings, the verbs, the links and the `rust` blocks. The folders also leave the language open, so the same tree could become a text in English or in another language.

## Open relation

The path `interrupt/earth-shock` says that the two words belong together, but not how. Earth Shock could be an interrupt, or a spell that an interrupt stops. Only a sentence with a verb settles this: *Earth Shock interrupts a cast*.

## Open order

Siblings are folders with the same parent, such as `kick` and `earth-shock` in `game/interrupt`. The folders do not say which of them comes first. The text has to choose an order.

# Order

In the path `interrupt/game/earth-shock`, two folders are swapped. Its syntax is right, because there is a name on each side of every slash. But the dictionary has no such path, so it leads nowhere. The syntax says how a path is written, and not whether it exists.

# Statement

```rust
progress + lockout
```

This [statement](/language/statement) belongs to `game/interrupt/lost-time`. The syntax of Rust wants an operand on each side of the plus. On the left is `progress`, the time that the enemy has already spent on the spell. On the right is `lockout`, the time in which the enemy cannot cast any spell of the same school.

## Error

In `progress +`, the operand on the right is missing. This is an error in the syntax, and it can be found without knowing what `progress` means.

# Reading

Whoever reads a path goes the opposite way, from the row back to the tree. This is called parsing. From `game/interrupt/earth-shock` come three folders, each inside the one before it.

## Double slash

In this dictionary, `game//earth-shock` is an error. Between the two slashes a name is missing, so nobody can tell which folder is the parent of `earth-shock`.
