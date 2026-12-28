A hash is a number that a fixed rule calculates from a content, and two different contents almost never have the same one.

# Dictionary

In computing, a hash is the [result of a hash function](https://en.wiktionary.org/wiki/hash). The hash function is the rule, and the hash is the number that comes out. This is the sense chosen here. A hash can also be a dish of [chopped food](https://www.merriam-webster.com/dictionary/hash), which is not meant.

# Etymology

*Hash* goes back to the French [*hacher*](https://en.wiktionary.org/wiki/hash), which means *to chop*.

# Usage

Other people use the word as well, and not always for a number.

## Football

In American football, the [hash marks](https://operations.nfl.com/rules-officiating/2026-nfl-rulebook) are short lines on the field. They have nothing to do with a calculation.

## Web

In a web address, the hash is the [part that begins with `#`](https://developer.mozilla.org/en-US/docs/Web/API/URL/hash). It is also called the fragment. This is a piece of the address and not a number calculated from it.

## Rust

Rust is a programming language. Its [`HashMap`](https://doc.rust-lang.org/std/collections/struct.HashMap.html) stores each value under a key and uses the hash of the key to find the value again. This is the same kind of number, but it serves to find something and not to check it.

# Heading

The example is the heading `# Kick` from the text of [`game/interrupt`](/game/interrupt). It is only an excerpt, so its hash is not the hash of the whole text.

## Bytes

A file contains this heading and nothing else. For the computer, its content is a row of bytes, which are small numbers. Here each character is one byte: the sign `#`, a space, the capital `K`, the small letters `ick` and a line feed. The line feed is an invisible character that ends the line.

## File hash

An [agent](/agents) calculates the hash from the bytes of the file. The fixed rule is called SHA-256, and the result is `b8ffdc14d7c310a356cb46babc9dfb7538624df1e80837d995aa0c7e4069cc00`. The same bytes and the same rule always give the same hash.

# Copy

```rust
expected == calculated
```

A second agent has a copy of the file and wants to know whether it is right. This [statement](/language/statement) gives the answer.

`expected` is the hash that the [principal](/agents/principal) has from a copy they trust. `calculated` is the hash that the agent gets from its own copy by the same rule. If the bytes are the same, the line is true.

## Full hash

A SHA-256 hash is written with 64 hexadecimal digits, which are the digits from 0 to 9 and the letters from `a` to `f`. Two hashes are equal only if all 64 digits are the same. At the first difference it is clear that they are unequal, and the comparison can stop.

## Without a newline

In another copy, the line feed at the end is missing. A person sees the same heading, but the bytes are different. The hash is now `7c9b7a53e129776865531f58bcc8681fdadcd30ceb0df65858adbb869284de88`. It already differs from the first one in its first digit.

## Collision

In a collision, different bytes have the same number. This is possible, because there are more contents than hashes. With a good rule, it is so rare that nobody expects to meet one.

# Blob

A blob is the form in which [Git](/git) stores the content of a file. Before the content, Git puts a [header](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects). It consists of the type, a space, the byte count and a zero byte, which marks the end of the header.

The file with the heading has 7 bytes, so its header is `blob 7` and the zero byte. Git calculates the hash from the header and the content together. With SHA-256, this is `65d069e354ecf71b47f1b857175b978cf5e803153281f2a67939bc4785d28ebd`. It is not the hash of the file alone, although the heading is the same.

# Repository

A repository is a folder whose versions Git records. Its rule for hashes is [chosen when it is created](https://git-scm.com/docs/git-init): SHA-1 or SHA-256. The same file has a different hash in each of the two kinds.

SHA-1 is the older rule. People have [produced a collision](https://git-scm.com/docs/hash-function-transition) for it on purpose, so it is no longer considered safe. That is why Git can also use SHA-256.

# Tree

A tree is Git's list of what is in a folder. For each file, it gives the filename, the hash of the blob and the mode, which says what kind of entry it is. The tree has a hash of its own.

## Changed text

If a text changes, its blob has another hash. This hash is in the tree of the folder, so the tree gets another hash, too. The same happens in every parent folder, up to the top.

## Empty files

All empty files have the same content, namely none, so their blobs have the same hash. Only the trees show the difference, because the filenames are there. In this dictionary, each path of names ends with such a file.

## Commit

A commit is one recorded version of the whole folder. It contains the hash of the top tree, so its own hash depends on every file and every filename.

## Annotated tag

An annotated tag is a name for a commit, together with a message. Git stores it as an object of its own, so it has a hash of its own, too.

# Registry

A [registry](/git/registry) is a store on the web from which others fetch a thing by its hash. There the hash is called a [digest](https://github.com/opencontainers/image-spec/blob/v1.1.1/descriptor.md). For SHA-256, it has the prefix `sha256:` before the digits.

## Dictionary rule

This dictionary proposes a rule: a blob lies in the registry uncompressed, with its header and its content. Then the digest is calculated from the same bytes as the hash in a Git repository with SHA-256. Apart from the prefix, both have the same digits.

## Compressed blob

Compressing means writing a content in a shorter form. The compressed blob has different bytes, so it has another digest. A very short content can even grow, because the compressed form has a tiny header of its own. For the heading `# Kick`, there is hardly anything to save.

# Search

A path leads to a word: `game/interrupt` is the place where the interrupt is explained. A hash leads to a text. Whoever has a text calculates its hash and looks for the same number among the known copies. A copy that nobody has listed is not found.

## Possible match

If the same hash is found, it is a possible match and no proof that one text was copied from the other. Independent writers can both write the heading `# Kick`. The hash does not say who the author is, nor which of the texts came first.

## Check of the bytes

A collision could also lead to the wrong text. Whoever wants to rule this out compares the bytes of the two texts directly.

# Author

A hash says nothing about the author. It is calculated only from the content, and whoever has the content can calculate it. If the origin of a text is unknown, the hash does not reveal it, so nobody can be given credit.

## Name

A commit names an author, but Git does not check this name. A signature says more. It is made with a secret key, so it shows that somebody with this key has signed.

## License

A matching hash is no permission to use a text. The permission comes from a [license](/git/license).

## Short text

The hash of a short text does not keep it secret. Anybody can guess headings, calculate the hash of each guess and compare. With `# Kick`, a match comes quickly, and then the text is probably known.
