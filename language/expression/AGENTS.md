An expression is the exact words with which somebody says something at one moment.

# Etymology

*Expression* goes back to a Latin word for [pressing](https://en.wiktionary.org/wiki/expression#Etymology). The origin does not say what is pressed, or how words come into it.

# Dictionary

In the dictionary, an expression can be a [wording](https://en.wiktionary.org/wiki/expression#Noun), a particular way of saying something. This is the sense chosen here, with one addition: the wording belongs to one moment. An expression can also be the [look on a face](https://dictionary.cambridge.org/dictionary/english/expression), which is not meant.

The word with the nearest sense is *utterance*. An utterance is a piece of [speech](https://en.wiktionary.org/wiki/utterance#Noun), while an expression can also be written.

# Usage

In other fields, an expression need not have a speaker or a moment.

## Python

[Python](/computer/python) is a programming language. There an expression is a piece of a program that can be calculated and then gives a [value](https://docs.python.org/3/glossary.html#term-expression).

## Rust

In the programming language Rust, an expression gives a [value](https://doc.rust-lang.org/reference/expressions.html), too. In this dictionary, a line of this kind is called a [statement](/language/statement) if it gives a word its value.

## Genetics

In genetics, expression is something that happens to a [gene](https://www.genome.gov/genetics-glossary/Gene-Expression): the information in it is used. Nobody says anything there. In the sense chosen here, somebody does, and the moment at which they do so has several parts.

# Moment

The example is an [agent](/agents) that works on a [proposal](/agents/proposal), a page about one word that is offered for a yes or no. Its [principal](/agents/principal) is the one who decides.

## Question

The agent asks the principal about a word in the dictionary, for example whether the definition fits.

## Answer

The principal's expression answers this question. What an expression answers is called its parent.

## Speaker

The speaker is whoever says the words, here the principal.

## Wording

The wording is kept verbatim, which means word for word. If the agent smooths a sentence, the result is no longer what the principal said.

## Reader

The [reader](/language/reader) is not a part of the moment. The expression stays the same, whoever reads it.

## Time

The time says when the words were said. Because it is a part of the expression, the same words can occur in more than one expression.

# Repetition

When the same words arrive twice, there can be two reasons.

## Delivery

A delivery can fail, and then the message is sent again. Such a retry is still the same expression, because the principal has spoken only once.

## New occasion

The principal can also use the same words on a new occasion, for example in answer to another question. This is a new expression with a time of its own.

## Meme

Two expressions can also have different words and an equal meaning. Then their wordings form a [meme](/language/meme), a pair of strings that mean the same. The pair can be read in either order, so it does not matter which wording came first. It does matter when the meaning has changed.

# Correction

The principal may find later that their words did not say what they wanted.

## Later choice

They then choose other words. This later choice is an expression of its own, and the agent goes by it from then on.

## Original

The original is retained and not overwritten. So a reader can still see what was said first and what was said afterwards.

# Commit

```rust
format!("tree {files}\n{answers}author {who} {when}\ncommitter {who} {when}\n\n{words}")
```

An expression is recorded as a [commit](/git/commit), a version that the program [Git](/git) keeps. This line builds the text of the commit. `format!` puts a value in the place of each name in curly brackets, and `\n` begins a new line.

`files` is the [hash](/git/hash) of the tree, Git's list of what is in a folder. A hash is a number calculated from a content. `answers` holds one line for each parent. `who` is the speaker, `when` is the time, and `words` is the wording. The speaker stands there twice, as the author and as the committer, who records the commit.

## Message

The message of a commit is the text at its end. Here it consists of the author's own words, so the agent adds nothing to it.

## Empty tree

An expression need not bring any files with it. Then the tree is empty, and the commit still has its message and its parents. Git allows [any number of parents](https://git-scm.com/docs/git-commit-tree), so one expression can answer several others.

## Reader

The line has no place for a reader, just as the moment has none. Whoever receives the expression may get it in another form.

# Document

A document is a file with a text, and an expression can be handed on in it.

## Bytes

For the computer, the document is a row of bytes, which are small numbers. The hash is calculated from them. With it, two agents can check that they have the same document.

## Size

The size is the number of bytes. Documents of different sizes are different, but an equal size does not show that they are the same.

## Revision

A revision is a changed version of the document. Its bytes are different, so it has another hash.

## Claimed author

A document can name an author. This is only a claim, because anybody can write a name into a file.

## Claimed time

The time in a document is a claim, too. The hash shows that the bytes are the same, but not that the author and the time are right.

# Origin

The origin of an expression is the moment from which it comes. An agent that finds an expression asks for its origin before it relies on the words.

## Notes

The same expression can stand in several notes. It is counted only once, because all the notes go back to one moment.

## Replay

In a replay, an agent goes through earlier expressions again. No action follows from this. If the principal once asked for a step, reading the request again does not ask for it a second time.

## Authorship

Authorship says whose words they are. It is no proof that the words are true, because an author can be mistaken. It is no permission, either: knowing who wrote a sentence does not allow the agent to do what it says.

## Permission

A permission comes from the principal, and it is found in their wording. It reaches as far as these words do. So it matters which words the principal chose and what else they could have said.

# Path

A speaker chooses one word after another. The path is the row of these choices. It is not the path of a folder.

## Token

A [token](/language/token) is a piece of a text that is taken as one whole. At each token, the speaker had alternatives, which are the other tokens that could have stood there.

## Alternatives

An alternative counts only if it is valid, which means that the text could have gone on with it.

## Dictionary

What is valid depends on the dictionary, and the dictionary changes. So a commit says which version of it is meant.

## Later branch

A branch is one of the ways in which the text could have gone on. If a word enters the dictionary only after the moment, its branch is excluded. The speaker could not have chosen it.

## Tree

All the branches together form a tree, and the path is one way through it. This is not Git's list of files, but it has a hash, too. With this hash, two agents can check that they are looking at the same tree.

## Sharing

Whoever shares a path passes on only the necessary branch. The others can contain something private, and the receiver does not need them.

## Choice

The choice shows what the speaker said. It does not show a preference, because the speaker may have liked another word just as well.

## Unnoticed option

The speaker may not have noticed an option at all. So the agent infers nothing from the fact that it was not chosen. Even the words that were chosen can leave something open.

## Date

A date is the typical case. If the month and the day are both written as numbers, the month can come before the day or the day before the month. If neither number is greater than twelve, the order is ambiguous. Earlier examples from the same speaker can help.

## Examples

An earlier date that fits both orders settles nothing. If its first number is greater than twelve, it cannot begin with the month. It is a counterexample, and a single one is enough to refute the rule that this speaker always puts the month first.

## Validity

A rule that fits all the earlier dates has been made to fit them. Whether it is valid shows only with a date that the agent has not seen before.

## Ambiguity

If the order is still open, the agent keeps both readings and says so. It does not quietly pick one of them.

# Reading

A reading is what somebody takes an expression to mean.

## Agent

The agent says in its own words what it has understood. So the principal can notice a misunderstanding, which a mere copy would hide.

## New expression

These words are a new expression. Its author is the agent, and it has a time of its own. The reading must therefore not be passed off as something that the principal said.

## Source

The reading names its source, the expression that was read, together with the time of that expression. So everybody can go back from the agent's words to the principal's.

## Homophone

A homophone is a word that sounds like another one. If spoken words are written down, the wrong one of the two can get into the text. The reading then says which word the agent takes to be meant.

## Task

The agent reads for a task, here the work on the proposal. The task decides which part of the expression matters.

## Summary

A summary is a shorter reading, and it is made for a task as well. What it leaves out can be important for another task, so the source is still needed.

## Word

The reading can show that a word in the dictionary does not mean what the principal means by it. Then the word needs a revision.

## Proposal

The agent puts the revision into a proposal, which gives the word its definition. What began as an expression of one moment can in this way become a meaning that holds for later texts.

## Review

In the review, the proposal is compared with what the principal said. If the reading was wrong, the principal says so, and this is again an expression.
