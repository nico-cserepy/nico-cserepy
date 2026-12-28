A description is the text under the title of a [proposal](/agents/proposal) that shows the whole new text of a folder and marks what has changed in it.

# Etymology

*Description* goes back to a [Latin word](https://en.wiktionary.org/wiki/description) for describing.

# Dictionary

In the dictionary, a description is an [account](https://www.merriam-webster.com/dictionary/description) of something [in words](https://en.wiktionary.org/wiki/description). Here the sense is narrower. The thing described is a proposed text, and the account contains this text itself.

# Usage

Other people describe other things, and their descriptions need not contain the thing itself.

## Metadata

HTML is the language in which web pages are written. There a description belongs to the [metadata](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/meta/name), which is information about a document.

## Schema

Schema.org is a vocabulary for data on the web. In it, [any thing](https://schema.org/description) can have a description, and not only a text.

## GitHub

GitHub is a website for projects. Whoever asks there for a change to be accepted opens a [pull request](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/proposing-changes-to-your-work-with-pull-requests/creating-a-pull-request) and can give it a title and a description. The description meant here stands in this place.

# Proposal

The example is the typical case: an [agent](/agents) offers its [principal](/agents/principal) a new text about a word.

## Folder

In this dictionary, each word is a folder. The proposal is about one such folder.

## Text

The text lies in the folder as a file with the name `AGENTS.md`. This is the text that the description shows.

## Pull request

The proposal has the form of a pull request. The principal finds the title there and the description below it.

## Title

The title is the path of the folder, for example `agents/check`. It names this one folder and no other.

# Boundary

```rust
outside == 0
```

This [statement](/language/statement) says whether the proposal keeps to its folder. `outside` is the number of changed files that lie outside the folder, and `==` means “is the same as”. A single such file is enough for a no.

## Deletion

A deleted file counts as well. It is no longer there, but its deletion is a change.

# Comparison

Inside the folder, the proposed text is compared with the earlier one. Only in this way can the description show what is different.

## Proposed file

The file with the proposed text is required. Without it, there is nothing to show.

## Common ancestor

[Git](/git) is the program that records the versions. After the agent has begun, the accepted version can change, too. So the earlier text comes from the common ancestor, a recorded version from which both sides have started. The command `git merge-base` finds it.

## First text

If the folder had no text before, there is nothing to compare. The first text is plain, which means that it has no marks.

## Unchanged part

What has stayed the same is plain, too. To find it, the two texts have to be divided into parts.

# Paragraph

The parts are paragraphs. If a paragraph is the same in both texts, the two can be matched, so that each is the partner of the other.

## Blank line

A blank line separates one paragraph from the next.

## Code block

A code block is a piece of a text that shows code. It counts as one paragraph.

## Order

The matched paragraphs stand in the same order in both texts. A paragraph that has moved past them therefore has no partner.

## Repetition

The same paragraph can occur several times, and then several matches are possible. The longest block of matching paragraphs that follow each other directly is chosen. If two blocks are equally long, the one that comes earliest in the old text is taken, and after that the one that comes earliest in the new text.

# Green

```rust
previous_text && new && !matched
```

The line says whether a paragraph is green. `previous_text` is yes if there was an earlier text, `new` if the paragraph stands in the proposed text, and `matched` if it has a partner. The sign `&&` means “and”, and `!` means “not”. In a first text, the answer is always no.

## Tip

The color comes from a tip, a kind of box that GitHub shows in green. The new paragraph stands in this box.

## Addition

An addition is a new paragraph that takes the place of no other. It stands there in green alone.

## Replacement

In a replacement, a new paragraph takes the place of an old one. The description shows both, and the green one comes after the old one.

# Red

```rust
old && !matched
```

The line says whether a paragraph is red. `old` is yes if the paragraph stands in the earlier text. The line need not ask whether there was such a text, because otherwise there would be no old paragraph.

## Caution

The color comes from a caution, the box that GitHub shows in red.

## Replacement

In a replacement, the red paragraph stands before the green one. So the principal first reads what was there and then what is to take its place.

## Removal

In a removal, nothing takes the place of the old paragraph. It stands there in red alone.

# Link

```rust
word_link && !code
```

A [link](/web/link) in the file may need another address in the description. The line says whether it gets one. `word_link` is yes if the link leads to a word of this dictionary, and `code` is yes if it stands in code.

## Word

In the file, the address of a word is a slash and the path of its folder. For the word [check](/agents/check), it is `/agents/check`. The slash stands for the top folder of the [repository](/git/repository), where Git keeps the dictionary.

## Branch

In the description, the link leads to the folder on the branch `next`. A branch is a line of work, and this one holds the copy that a [join](/git/join) makes from the accepted version and the open proposals.

## Web address

A link to another website keeps its address.

## Code

Code is excluded. An address that stands in it is shown exactly as in the file.

## Reversal

The change of the addresses can be reversed. This is needed when the description is compared with the file.

# Copy

```rust
plain == proposed
```

The line says whether the description really contains the proposed text. `plain` is a copy that is made from the description by taking away everything that was added to the text. `proposed` is the text in the file.

## Red

The red paragraphs are omitted from the copy, because they belong only to the earlier text.

## Green

Of a green paragraph, the text stays in the copy, and the box does not.

## Byte

A byte is one of the small units that a file is made of. The copy and the file have to be the same in every byte, so even a missing space is a difference.

## Mismatch

If there is a mismatch, the description is refused. Otherwise the principal could say yes to a text that is not the one in the file.
