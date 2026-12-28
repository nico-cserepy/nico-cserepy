An embedding is a list of numbers that stands for a thing, made so that similar things have lists that lie near each other.

# Etymology

[*Embedding*](https://en.wiktionary.org/wiki/embedding) is the verb *embed* with the ending *-ing*. The ending turns the verb into a noun, which can stand for an act or for its result. In *embed* there is the word [*bed*](https://en.wiktionary.org/wiki/embed), so an embedded thing lies in something else as in a bed. The word does not say what this something is.

# Dictionary

In the dictionary, an embedding can be the [placing of one thing in another](https://dictionary.cambridge.org/dictionary/english/embedding). In mathematics, it puts one structure into another. It can also be the [representation of a thing as a vector](https://en.wiktionary.org/wiki/embedding), which is a list of numbers.

The last sense is the one chosen here, with one condition: similar things have nearby lists. The other two are not meant, but they are common in other fields.

# Usage

Which sense somebody means depends on the field.

## Language model

A language model is a program that has learned from many texts how words are used. In this field, a [word embedding](https://en.wikipedia.org/wiki/Word_embedding) is a list of numbers for a word. This is the meaning here. In some models, the list also depends on the context, which is the text around the word.

## Web

On the web, the element `embed` puts [external content](https://developer.mozilla.org/en-US/docs/Web/HTML/Reference/Elements/embed) into a [page](/web/page). This is another meaning, because nothing is turned into numbers. The content only gets a place in something else.

## Mathematics

In mathematics, an embedding puts [one structure inside another](https://en.wikipedia.org/wiki/Embedding). A structure consists of things and the relations between them. This is another meaning, too, but it is close to the one here, because in both cases something has to be kept.

# Mathematics

The whole numbers, for example, are embedded in the fractions. The number 2 becomes 2/1, and 3 becomes 3/1. The sum of 2 and 3 is 5, and the sum of the two fractions is 5/1. So the sums are kept.

With words, it is the similarity that has to be kept. For this, a word first has to be turned into numbers.

# Table

The example is a dictionary. Each word in it is a thing, and its list of numbers is a row in a table.

## Question

Each column of the table is a question about the word, and it has a short [name](/language/name):

- `form`: Is the word about the forms of words?
- `order`: Is it about the order of parts?
- `piece`: Does it stand for a piece of a text?
- `rule`: Is it about rules?

## Yes and no

A yes is written as 1.0 and a no as 0.0. So the answers to all the questions become a list of numbers, and this list represents the word.

## Rows

All the rows together are a [tensor](/mathematics/tensor) with two sides, the word and the question. Similar words get similar answers, so their rows lie near each other. This is true only if the answers are right.

# Answers

The answers come from a [reader](/language/reader). They read the whole entry of a word before they answer the questions, because a single sentence may leave something out.

## Three words

[Grammar](/language/grammar) is about order, forms and rules. [Syntax](/language/syntax) is about order and rules, but not about forms. A [token](/language/token) is a piece of a text, and this is its only yes. So the table has these rows:

| | form | order | piece | rule |
|---|---|---|---|---|
| grammar | 1.0 | 1.0 | 0.0 | 1.0 |
| syntax | 0.0 | 1.0 | 0.0 | 1.0 |
| token | 0.0 | 0.0 | 1.0 | 0.0 |

## This folder

The same answers lie in this folder as labels, which are names for the yes answers. Under `answers/labels/syntax` there are `order` and `rule`. A name that is present means one, and a name that is absent means zero.

In the table, the row of *syntax* looks more like the row of *grammar* than like the row of *token*. How much more can be calculated.

# Closeness

```rust
shared / (first + second - shared)
```

The closeness is the share of the yes answers that two words have in common. `first` is the number of yes answers for *syntax*, which is 2. `second` is the number for *grammar*, which is 3. `shared` counts the questions with a yes for both words. These are `order` and `rule`, so it is 2.

## Double count

`first + second` counts every shared yes twice, once for each word. So `shared` is subtracted once. What remains is the number of questions with a yes for at least one of the words, here 3.

## Result

For *syntax* and *grammar*, the closeness is 2 / 3, or about 0.67. *Syntax* and *token* share no yes, so their closeness is 0. If two words have exactly the same yes answers, it is 1.

## Nonempty union

At least one of the two words must have a yes. Otherwise the line would divide by zero, and the result would say nothing.

## Same column

A yes is shared only if it stands in the same column for both words. A program recognizes the column by its name.

# Spelling

*Order* and *sequence* can have the same meaning, but they are spelled differently. As names, they make two different columns. If one word has its yes under `order` and another has it under `sequence`, the program finds nothing shared.

So each question needs one name that is used for all the words. Then every word can be compared with every other.

# Nearest word

The nearest word is the one with the greatest closeness. In the table, *grammar* is the nearest word to *syntax*.

## Search

This helps an [agent](/agents) with a search. If it searches for *syntax*, it can also find *grammar*, a related word that it did not ask for.

## Lookup

A lookup is different. Whoever looks up a name wants the entry with exactly this name and not a similar one. So the closeness can suggest a word, but it cannot replace the name.

## Chosen questions

Even a suggestion can be a coincidence, because somebody has chosen the questions. If the table had only the columns `order` and `rule`, *syntax* and *grammar* would have the same row. Their closeness would be 1, although they do not mean the same.

## Similar use

The numbers can also come from the use of the words. This is the idea of [distributional semantics](https://en.wikipedia.org/wiki/Distributional_semantics): words that are used in a similar way have similar meanings. Then nobody has to choose questions. But one word can also be used in two ways.

# Token

The word *token* has two such meanings. In a path of this dictionary, a token is a whole name. For the language model BERT, it can be a piece of a word.

## Single row

If the word has only a single row, both meanings are mixed in it. The row then describes neither of them exactly.

## Separate rows

With separate rows, each meaning has its own numbers. But the word looks the same in both cases, so it does not show which row applies. Only the text around it can show this.

# Text

A text can have a list of numbers, too. A simple way is to add up the rows of its words, column by column. For a text with the words *syntax* and *grammar*, this is the sum:

| | form | order | piece | rule |
|---|---|---|---|---|
| sum | 1.0 | 2.0 | 0.0 | 2.0 |

## Topic

The largest numbers are those for `order` and `rule`. So the sum gives a hint about the topic of the text.

## Lost order

The sum does not show which word came first. “Syntax is a part of grammar” and “Grammar is a part of syntax” have the same sum, but they do not say the same.

The sum also belongs to the text as a whole. What a single word means at its place needs a list for this place.

# BERT

BERT is an example of a language model that calculates such lists.

## Input table

BERT gets a text as a row of tokens, which can be pieces of words. They are its [input](/computer/input). For each token, the model [looks up a row](https://huggingface.co/docs/transformers/model_doc/bert) in a table. At this step, the same token has the same row in every text.

## Context

From these rows, the model calculates new lists, and the context has an influence on them. So the same word can have different numbers in two texts. In this way, the two meanings of *token* can get different lists, although nobody has made separate rows for them.

## Training

The numbers in the model come from training, in which it learns from many texts. Nobody has given its columns names. So two lists can lie near each other, but no column says why. In the table of the dictionary, the names of the columns say it.
