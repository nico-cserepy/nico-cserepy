A token is a piece of a text that a [reader](/language/reader) takes as one whole, and in this dictionary such a piece is a whole [name](/language/name).

# Etymology

The English word *token* goes back to an [Old English word for a sign](https://en.wiktionary.org/wiki/token).

# Dictionary

Today, a token can be a [unit of a text](https://en.wiktionary.org/wiki/token). This is the sense chosen here, and the unit is always a whole name. A token can also be a kind of [coin](https://dictionary.cambridge.org/dictionary/english/token), which is not meant.

# Usage

Other people do not always mean a whole name when they speak of a token.

## Rust

In the programming language Rust, a line is made up of tokens, and [punctuation](https://doc.rust-lang.org/reference/tokens.html) is one kind of them. This is close to the sense here, but a punctuation mark is not a name.

## Translation

A program that translates can cut a word into [smaller pieces](https://arxiv.org/abs/1508.07909). Such a piece is a unit of a text, too, but it can be less than a whole name.

## Access

A [bearer token](https://www.rfc-editor.org/rfc/rfc6750.html) is about access and not about the parts of a text. The bearer is whoever has the token.

# Bearer token

In the typical case, the token gives its bearer access to a resource, such as a protected file. Nobody else should get this access, so the token is a [secret](/agents/secret). It is not a piece of a text that somebody reads, and so this is another sense.

# Path

The example of the sense chosen here is the path `game/interrupt/earth-shock`. A reader takes each name in it as a whole and finds three tokens.

## Slash

The slash is the separator. It shows where one name ends and the next one begins. It is outside the count, so there are three tokens and not five.

## First name

The first token is `game`. It stands for the [game](/game), to which the other two names belong.

## Second name

The second token is `interrupt`. An [interrupt](/game/interrupt) is an action that stops the spell of an enemy.

## Last name

The last token is `earth-shock`, the name of a [spell](/game/spell). It consists of two words and is still only one token.

# Earth Shock

[Earth Shock](https://zephras.com/forever/enUS/spell/8042) is a single spell in the game, and it is used as an interrupt. The two words together are its name, so neither of them is a token alone. What stands between them depends on the place.

## Path

In a path, a hyphen joins the two words: `earth-shock`.

## Heading

In a heading, there is a space instead: “Earth Shock”. The token is the same, so a space does not always end a name.

## Comma

In a list of spells, such as “Kick, Earth Shock”, the comma stands between two names. So the list has two tokens, although it has three words.

## Trailing comma

A comma can also come right after a name, as in “Earth Shock, an interrupt”. It does not belong to the name, so the token ends before it.

## Longest name

A reader could stop after `earth` and take this as a name. But the longest name that fits is the token, and here that is `earth-shock`.

# Whole word

A shorter word can also be hidden inside a single word. *Interrupt* begins with the letters *in*, and *in* is a word, too. But a token never ends in the middle of a word, so the reader takes *interrupt* as a whole.

## Unknown word

A whole word can also be unknown, which means that it is not a name in this dictionary. Then it has its ordinary sense.

# Vocabulary

Which names are known depends on the [vocabulary](/language/vocabulary). It contains all the words for which somebody has proposed a meaning.

## Proposed name

A name counts as soon as it stands in a [proposal](/agents/proposal). The reader takes it as a token even before the merge, with which the [principal](/agents/principal) accepts the meaning.

## Closed proposal

A proposal can also be closed without a merge. Then the meaning is rejected, but the name is retained. So the reader still recognizes the token and does not give it the rejected meaning.

## Same name

Two folders can have the same name with different meanings. The token looks the same in both cases, and the [scope](/language/scope) decides between them: the nearest folder counts. A name is thus one token for everybody who goes by this vocabulary.

# Language model

A language model is a program that has learned from many texts how words are used. It does not go by the names of this dictionary. The typical example of its tokens is a piece of a word, and each piece has a number.

# Saved text

If a text is saved for a later model, either these numbers or the written names can be kept.

## Piece numbers

A different model can have a different number for the same piece. So the saved numbers can be reused only by a model with the same vocabulary. Here this word means the model's own list of pieces and their numbers.

## Path

A saved path does not depend on such a list. The next model makes a new cut and gets its own pieces from it. For a reader of this dictionary, `game/interrupt/earth-shock` still has the same three tokens.
