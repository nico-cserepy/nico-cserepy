A wiki is a website on which visitors write and correct the same [pages](/web/page) together.

# Dictionary

In the dictionary, a wiki is a website that [many people edit together](https://en.wiktionary.org/wiki/wiki), or one on which [visitors can make corrections](https://www.merriam-webster.com/dictionary/wiki). Both describe the sense chosen here.

The word with the nearest sense is *forum*. In a forum, people write separate messages, and each message stays the text of its author. In a wiki, they all work on the same text.

# Etymology

*Wiki* goes back to the [Hawaiian word for *quick*](https://en.wiktionary.org/wiki/wiki). It comes from WikiWikiWeb, which was the name of a website.

# Usage

Other people use wikis for different purposes.

## Wikipedia

Wikipedia is an encyclopedia in the form of a wiki. It calls each stored version of a page a [revision](https://en.wikipedia.org/wiki/Help:Permanent_link).

## Wiktionary

Wiktionary is a dictionary in the form of a wiki. DBnary is a [collection of data](https://kaiko.getalp.org/about-dbnary/dataset) made from it, in which the senses of the words can be found one by one.

## Repository

A repository is where Git keeps a project with all its versions. On GitHub, a repository can have [a wiki for its documentation](https://docs.github.com/en/communities/documenting-your-project-with-wikis/about-wikis), which explains the project to others.

# Word

The example is an [agent](/agents) that writes the word *page* in a reply and wants to show what it means by it. Where it looks depends on whose word it is.

## Principal

If the word comes from the [principal](/agents/principal), a definition that the two share comes first. A wiki does not take its place.

## Agent

If the word is the agent's own, it has its ordinary meaning. For this, the agent uses Wiktionary.

## Wikipedia

Wikipedia explains a topic and not the senses of a word. So the agent uses it when the question is about the thing itself, for example how web pages are built.

# Sense

A sense is one of the meanings that a word can have. An entry in Wiktionary belongs to a spelling, so it contains all the senses of the words that are spelled this way. The entry on *page* has both the web page and the leaf of a book.

## Sentence

In the sentence that the agent writes, the word has only one meaning. So the agent looks for the one sense in the entry that fits the sentence.

## No match

If no sense fits, the agent reports this. It does not take the nearest one as if it were right.

## Several matches

If several senses fit, the agent reports this as well.

# Revision

A revision is one stored version of a page in a wiki. A permanent [link](/web/link) leads to exactly this version, even if somebody changes the page later.

## Whole entry

A permanent link to a dictionary entry shows the whole entry, with the pronunciation and every sense. It does not show which sense the agent means.

## Changed number

The number of a sense does not help for long. If somebody puts the senses in a different order, the second one can become the third. A text that speaks of the second sense then points to the wrong one.

# Release

A release is a version of a collection that is published with a date. DBnary has its releases as [dated files](https://kaiko.getalp.org/static/ontolex/en).

## Sense link

A sense link leads to a single sense and not to the whole entry. Its label, which is the words that the link lies on, gives the meaning and the release date. For *page*, the label says “a web page” and adds the date.

## Live address

A live address always shows the latest release. So the page behind it can change after the agent has written its reply.

## Changed page

If the page has changed, the dated file still has the old content. Each sense has an id there, a sign that stands for this sense alone. With the date and the id, a [reader](/language/reader) can find the sense that the agent meant.

# Reply

```rust
code || !sense_link || dated_label
```

This [statement](/language/statement) checks a reply. `code` is true if the text is code, `sense_link` if it has a sense link, and `dated_label` if the label contains a date. The sign `!` means “not” and `||` means “or”. So the answer is no only if a sense link outside code has no date in its label.

## Date

A date alone is not enough. The line does not notice if the label gives the wrong meaning or if the sense does not fit the sentence. This is left to the agent's judgment.

# License

A [license](/git/license) says what others may do with a work. The texts of Wiktionary are under [CC BY-SA](https://en.wiktionary.org/wiki/Wiktionary:Copyrights), a license with conditions.

## Copy

If the agent copies the explanation of a sense, it names the source and adds a link to the license.

## Adaptation

An adaptation is a changed copy, for example a shortened explanation. The agent marks the changes. Whoever publishes an adaptation has to put it [under the same license](https://creativecommons.org/licenses/by-sa/4.0/deed.en).
