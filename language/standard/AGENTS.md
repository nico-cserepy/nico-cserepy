A standard is a shared rule by which things from independent makers fit together.

# Etymology

*Standard* goes back to a word for a [flag](https://en.wiktionary.org/wiki/standard#Etymology) at which people gathered. Here it stands for a rule and not for a flag.

# Dictionary

In the dictionary, a standard can be a [rule that many people share](https://en.wiktionary.org/wiki/standard#Noun). This is the sense chosen here. It can also be a [level of quality](https://dictionary.cambridge.org/dictionary/english/standard), as when somebody's work is of a high standard. This sense is not meant.

The word with the nearest sense is *specification*, which is a [set of requirements](https://en.wiktionary.org/wiki/specification#Noun). A single maker can have a specification alone. A standard is shared.

# Usage

Other people share such rules in very different fields.

## Rust

A computer stores a text as bytes, which are small numbers. UTF-8 is a standard for the [encoding](/computer/encoding), the rule that says which bytes stand for which characters. In the programming language Rust, the function [`from_utf8`](https://doc.rust-lang.org/std/str/fn.from_utf8.html) checks whether bytes follow this standard.

## Web

RFC 3339 is a standard for writing a [date and a time](https://www.rfc-editor.org/rfc/rfc3339.html) on the internet. With it, one program can read a date that another program has written.

## Archive

An [archive](/web/archive) is a collection of records that are kept. The SWHID is a standard for the [identifier](https://www.swhid.org/specification/v1.2/5.Core_identifiers) of a piece of software, a sign that stands for this piece and no other. Here, as in the other two examples, the word has the sense chosen above.

# Agreement

A standard works because its makers agree on something.

## Definition

They agree on a definition. It says what a thing has to be like so that it fits another one.

## Independent makers

The makers are independent, so they need not know each other. It is enough that each of them follows the same definition. The typical case is a thread.

# Thread

A thread is the groove that winds around a screw.

## Screw

A nut has a thread on its inside. One maker produces the screw and another the nut. If both follow the same standard, the nut can be turned onto the screw. If they do not, it may jam or fall off.

## Markings

Markings are signs that say which thread is meant. Whoever reads them can choose the right nut before trying it.

# Bytes

Bytes cannot be tried on like a nut, but a program can check them.

```rust
str::from_utf8(bytes).is_ok()
```

This [statement](/language/statement) asks whether the bytes are valid UTF-8. `from_utf8` tries to read them as a text, and `is_ok` says whether this has succeeded. The answer is yes or no.

## Encoding

In UTF-8, some characters need more than one byte. The first byte says how many belong together, and each byte after it is called a continuation. If a continuation is missing, or if one stands where no character has begun, the answer is no.

A yes means that the bytes form a text. It does not say how the text is to be understood.

# Date

A date is a text whose numbers can be misunderstood, even if every character is right.

## Month

The month and the day are both small numbers. If their order is left open, the same numbers can stand for two different dates. The standard fixes the order: first the year, then the month, then the day.

## Profile

A large standard can allow many ways of writing the same date. A profile is a subset of it, which keeps some of these ways and leaves out the others. RFC 3339 calls itself such a profile. A program that follows it has fewer forms to deal with.

# Archive

In an archive, two people should get the same identifier for the same record, even if they work independently. So the standard says what the identifier is calculated from.

## Content

The identifier of a file is calculated from its content alone. The name of the file is not part of it, so a rename leaves the identifier as it was.

## Directory

A directory is a folder. Its identifier contains a [hash](/git/hash), a number that is calculated here from the list of what lies in the folder. The names of the files stand in this list. If one of them is renamed, the directory has another hash.

# Edition

A standard is itself a text, and its content can change. An edition is one published version of it.

## Draft

Before that, the text is a draft and can still become different. So whoever uses a draft discloses that it is one.

## Publication

With its publication, the draft becomes an edition. From then on, all makers can follow the same text. A later change needs a new edition.

## Enterprise language

X.911 is a standard for an [enterprise language](https://www.itu.int/rec/T-REC-X.911-201409-I/en), which has words for describing the purpose of a computer system. The address names the edition: `201409` stands for the year 2014 and the ninth month.

## Agent

An [agent](/agents) can be the [reader](/language/reader) of a standard. It reads one particular edition, and what it learns there holds for this edition. Another edition may say something else.
