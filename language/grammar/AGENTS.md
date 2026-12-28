A grammar is a set of rules that says of every text whether it belongs to a certain language.

# Etymology

*Grammar* came into English through the French word *gramaire*. This goes back to the Latin *grammatica* and further to the [Greek *gramma*](https://en.wiktionary.org/wiki/grammar), a word for writing. So the origin tells us about writing, but it does not mention any rules yet.

# Dictionary

In the dictionary, grammar is the [rules for the forms of words](https://dictionary.cambridge.org/dictionary/english/grammar) and for the way they are combined. The rules are what is meant here. A grammar can also be a [book about such rules](https://en.wiktionary.org/wiki/grammar), which is not meant.

The word with the nearest sense is [*syntax*](/language/syntax). Syntax is only about the order of the parts and how they are grouped, while grammar also covers the forms of words. Most people know such rules from the languages that they speak, but other languages have them, too.

# Usage

Other people use the word in the sense meant here, even for languages that nobody speaks.

## Formal language

In mathematics and computer science, a string is a row of signs, and a formal language is a set of strings. A [formal grammar](https://en.wikipedia.org/wiki/Formal_grammar) says which strings belong to the set. Programming languages can be described in this way.

## Python

[Python](/computer/python) is such a programming language, and its manual contains the [full grammar](https://docs.python.org/3/reference/grammar.html). A parser, which is a program that reads a text by the rules, is made from it. But a text does not have to be a program to have a grammar.

## JSON

JSON is a format for data. One of its forms is the array, a list of values in square brackets. The grammar puts a [comma between two values](https://www.rfc-editor.org/rfc/rfc8259.html) and allows none after the last. With one comma too many, the whole text is no longer JSON, even if everything else in it is right.

# Language

So a language, in the sense meant here, is made up of whole texts. All the texts that fit the rules belong to it, and no others do.

A [reader](/language/reader) who has the rules can take any whole text and answer yes or no. There is nothing in between. This is easiest to see in a language that has very few rules.

# Name

The [names](/language/name) of the folders in this dictionary form such a language. Each name is one whole text. Two of them are `interrupt` and `earth-shock`: an [interrupt](/game/interrupt) is an action that stops an enemy's spell, and Earth Shock is a spell that does this.

## Spelling

A name should be a noun in small letters. The small letters are a matter of spelling, so a rule can check them. Whether a word is a noun cannot be seen from its letters, so a reader has to judge that. The language described here is therefore only the spelling.

## Other rules

It is also only the spelling of ordinary names. The address of a source can be a path of folders, too, and a [statement](/language/statement), which is a line of Rust that gives a word its value, can be the name of a file. Both follow other rules.

## New name

The rule is meant for new names. Some existing names do not fit it, for example `world-of-warcraft` in the folder `game/interrupt/kick`. To see why, one has to know how a name may be built.

# Syntax

The syntax builds a name step by step from its smallest part:

1. A letter is one of the small letters of the English alphabet, from `a` to `z`.
2. A word is a row of letters. It has at least one, so it is never empty.
3. A name begins with a first word. A hyphen and a second word may follow, but only as a pair.

The name `interrupt` consists of the first word alone, and `earth-shock` also uses the pair. In `world-of-warcraft`, a second pair follows, and no rule provides for that. So the rules settle at every point of a name how it may go on.

# Next letter

Suppose that somebody reads a name letter by letter and has reached `earth`. There are three possibilities. Another letter can follow, and then the word is longer. A hyphen can follow, and then a second word begins. Or the name ends here, because `earth` is already a complete name.

After the hyphen, only a letter is possible. The name cannot end there, because the second word would be missing. Each of these steps is so simple that a program can take over the reading.

# Parser

```rust
name.split('-').count() <= 2 && name.split('-').all(|part| !part.is_empty() && part.bytes().all(|b| b.is_ascii_lowercase()))
```

This line is the parser for the spelling of ordinary names. Its input is the text of one name, and its answer is a yes or a no. For a yes, both sides of the first `&&`, which means “and”, have to be true.

## Part

`split` cuts the name at every hyphen, and `count` counts the parts. There may be at most two. The second half of the line looks at each part. The sign `!` means “not”, so no part may be empty. What remains to be checked is what a part is made of.

## Byte

A byte is a small unit of data. ASCII is a table that gives each of its signs one byte. `is_ascii_lowercase` asks whether a byte is a [small letter from this table](https://doc.rust-lang.org/std/primitive.u8.html).

Digits and the hyphen are in the table, too, but they are not small letters. A digit therefore leads to a no. The hyphens have already been removed by `split`.

## Yes

For `interrupt`, there is one part, and for `earth-shock`, there are two. All of them consist of small letters, so the parser says yes to both names.

## No

The parser refuses `game-earth-shock` because of the third word, and `world-of-warcraft` for the same reason. In `earth-`, the hyphen is at the end, so the second part is empty. In `earth--shock`, the double hyphen leaves an empty part in the middle. The answer is the same each time, and it does not include the reason.

## Recognizer

A parser that gives only a yes or a no is called a recognizer. Others also build a tree, which shows how the parts of a text belong together. For the question whether a name is spelled correctly, no tree is needed.

But a name seldom stands alone, and this parser does not know the slash that joins it to others.

# Path

A path needs one more rule: it begins with a name, and then a slash and another name can follow as often as needed. The rule for the name stays as it is and is simply used again.

The repetition is optional, so the single name `interrupt` is already a path. In `game/interrupt/earth-shock`, the slash and the name are repeated twice. The rule accepts every row of names that is built in this way, whether or not somebody has created the folders.

# Folder

The path `earth-shock/interrupt/game` has the right spelling, too, but the folder is missing. So a yes from the grammar does not promise that a path leads anywhere.

Even if the folder exists, the grammar does not say what its name means. The [principal](/agents/principal) decides that. The grammar judges only the form, and this is also true of a language that people speak.

# English

In English, the form of a verb depends on the subject, which is the word that says who or what does something. With a singular subject, it is “the name fits”. With a plural subject, it is “the names fit”.

“The names fits” is wrong, although each word exists and the order is right. Only the form of the verb does not match the subject. This dictionary cannot change such a rule of English, but it can change its own rule for names.

# Writer

The writer of a grammar is whoever sets its rules. A new rule could allow a third word. Then `game-earth-shock` and `world-of-warcraft` would belong to the language, although not a single letter in them has changed.

The old parser would still refuse both, because its line allows at most two parts. It does not notice that the rule is new. So the line has to be changed together with the rule, or the parser answers for a language that is no longer the one meant.
