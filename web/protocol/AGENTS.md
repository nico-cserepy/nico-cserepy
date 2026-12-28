A protocol is a set of rules for an exchange of messages: it says whose turn it is, which messages are allowed and what they mean.

# Etymology

*Protocol* goes back to a [Greek word](https://en.wiktionary.org/wiki/protocol) for a first sheet that was glued on. This origin tells of a sheet and of glue, but not yet of rules for messages.

# Dictionary

Today, a protocol can be a set of [rules for communication](https://www.merriam-webster.com/dictionary/protocol), especially for the [exchange of data](https://en.wiktionary.org/wiki/protocol). This is the sense chosen here. A protocol can also be a [diplomatic record](https://en.wiktionary.org/wiki/protocol) or the [rules of formal conduct](https://www.merriam-webster.com/dictionary/protocol). These two senses are not meant.

Two other words have a near sense. A contract contains a promise, while a protocol itself promises nothing and only says what a message means. A format settles the form of a single message, while a protocol covers the whole exchange.

# Usage

Other people have such rules in different fields, and one of the four examples is only a distant relative.

## Web

An address on the web begins with a [scheme](https://www.rfc-editor.org/rfc/rfc3986.html), such as `https`. The scheme says by which rules the rest of the address is to be understood.

## Rust

Rust is a programming language. There the [keyword `fn`](https://doc.rust-lang.org/reference/items/functions.html) announces a function. No messages are exchanged, so this is not a protocol in the sense chosen here. But as with the scheme, a fixed word tells the [reader](/language/reader) what follows.

## Agora

Agora is a protocol for [agents](/agents). With it, they can also write to each other in [plain language](https://arxiv.org/abs/2410.11905), that is, in ordinary sentences. So not every message needs a fixed form.

## Payments

AP2 is a protocol for payments by agents. It uses a [mandate](https://ap2-protocol.org/ap2/specification), a permission that says what an agent may pay for. Before it comes to a payment, each side has to know when it may send something.

# Turn

A turn is the moment at which one side may send a message. The example is a server, which is a program that offers something, and a client, which is a program that wants to use it. Here the server begins. In other protocols, such as [MCP](/web/protocol/mcp), the client sends the first message.

## Server

The server offers a list of versions of the protocol. Then it is the client's turn.

## Client

The client answers with one version from the list.

```rust
sender == expected && offered.contains(&answer)
```

This [statement](/language/statement) says whether the answer is allowed. `sender` is the side that has sent it, and `expected` is the side whose turn it is. `offered` is the list, and `answer` is the chosen version.

The sign `&&` means “and”, so both halves have to be true. The single `&` only says that the line looks at the answer without using it up.

## Grammar

A [grammar](/language/grammar) can say whether the [name](/language/name) of a version is spelled correctly. This is not enough for an answer. If the server has not offered the version, the protocol refuses it, even though the name is valid.

## History

The history is all that has been sent before. Perhaps the client has always chosen the same version so far. Another version from the list has then never been seen in the history, but it is allowed all the same. What counts is the offer and not the habit.

## Next token

A [token](/language/token) is a piece of a text that is taken as one whole. After each token, the protocol says who the next sender is and which message is allowed. So it settles at every point how the exchange may go on.

# Continuation

A continuation is everything that still follows from one point until the exchange is complete. In the example, the exchange is complete with the client's answer.

## Prefix

The prefix is the part that has already been sent. It decides which exchanges remain possible. If the server has offered two versions, two continuations remain, because the client can choose the one or the other.

## Stop

```rust
continuations.iter().any(|tail| tail.is_empty())
```

Each `tail` is one continuation. The line asks whether one of them is empty, which means that nothing more has to follow. After the server's list, it is false, because the answer is still missing. After the answer, it is true.

If the line is true, the exchange may stop, but it does not have to. If there is another continuation besides the empty one, it may also go on.

## Empty set

An empty continuation is not the same as no continuation. If the whole set is empty, the prefix is invalid, and no further message can repair it. This is so after a version that was not offered. The line is false here, too, so it does not distinguish an invalid exchange from an unfinished one.

## Same choices

Two different prefixes can leave the same choices. Then the same rule holds for both. In the example, this is so after each of the two possible answers, because only the stop remains.

The stop ends the exchange, but not always what was said in it.

# Promise

With some messages, the sender promises something. The typical case is an order that an agent sends to a seller for its [principal](/agents/principal).

## Order

An order promises a payment. Whoever sends it says more than that they would like to have a thing.

## Shared meaning

The protocol gives the order the same meaning for both sides. This is no permission. The order may be allowed at this point of the exchange, and still the agent may not be allowed to make the promise.

## Last message

The promise is still binding after the last message. So the agent needs the principal's approval before it sends the order.

## Format

The format of the message is the agent's own choice. The promise in it is not.

## Undecided

If the principal has not yet decided about the promise, the agent asks first and sends nothing until then. But the principal can also decide in advance.

# Mandate

A mandate is a permission in which the principal settles beforehand what the agent may buy.

## Signature

The principal reviews the mandate and then signs it. The signature stands for their approval.

## Card

The agent does not get the principal's card. It has only the mandate, and this reaches no further than its limits.

## Limits

The mandate names the item and the seller. It also has a price limit and an expiry, the time at which it ends.

## Single use

A mandate is meant for a single use. It can be used again only if it contains an explicit exception.

## Outside a limit

If a purchase would be outside a limit, for example because the price is too high, the agent asks the principal.

## Unknown limit

A mandate can also contain a limit that is unknown to whoever checks it. Then the purchase is refused, because nobody can say whether the limit has been kept. So both sides need to know the same rules.

# Agreement

In an agreement, two sides settle which rule they both follow.

## Strangers

Two agents that are strangers to each other have no common rule yet. They begin in plain language.

## Repeated message

If the same kind of message is repeated again and again, a short rule can take the place of the long sentences. The two agents agree on it and write it down.

## Rule text

The written rule is the rule text. Its label is not enough to recognize it, because two different files can have the same label.

## Hash

A [hash](/git/hash) is a number that is calculated from a content. Each side calculates it from its own copy of the rule text.

```rust
local_hash == remote_hash
```

`local_hash` belongs to the side's own copy, and `remote_hash` comes from the other side. If the line is true, both can assume that they have the same text, whatever its label is.

## Changed rule

If the rule is changed, its text has another hash. The old agreement does not cover it, so a new one is needed.

## Refusal

A side can also refuse a rule. Then both return to plain language. Since a message can thus follow one rule or another, its reader has to see which one it is.

# Beginning

The beginning of a text can tell its reader how the rest is to be read.

## First sign

The reader meets the first sign before all the others. So this sign can already settle the reading.

## Message

A message can begin with a command. The recipient then knows from the start what is to be done with the rest.

## Path

In a path, the first folder has this task.

```rust
path.split_once('/').is_some_and(|(first, _)| first == expected_folder)
```

The line cuts the path at the first slash. `first` is the part before it, and `expected_folder` is the folder with which the path should begin. The sign `_` stands for the rest, which is not checked.

If `game` is expected, the line is true for `game/interrupt`. For a path without a slash, it is false.

## File

With a file, the reader looks at the other end: the ending of its name says how it is to be read. In `AGENTS.md`, this is `.md`. An address on the web has its sign at the beginning again.

# Scheme

The scheme is the part of an address before the separator `://`. It names the protocol, and so the protocol comes first. In `https://en.wiktionary.org/wiki/protocol`, the scheme is `https`.

## Prose

In prose, the address is the target of a [link](/web/link). The reader sees the words on which the link lies and not the address itself.

## Reply

In a [reply](/agents/reply), an address could still stand openly and lack its scheme. A line looks for this in each word:

```rust
!common_path || word.contains("://")
```

The sign `!` means “not”, and `||` means “or”. So a word passes if it contains no common path or if it contains the separator.

## Common path

```rust
[".com/", ".org/", ".net/", ".edu/", ".gov/", ".io/", ".ai/", ".dev/", ".host/"].iter().any(|end| word.contains(end))
```

This line gives `common_path` its value. It is true if the word contains one of nine common endings of a site, directly followed by a slash. In `en.wiktionary.org/wiki/protocol`, this is `.org/`. The separator is missing there, so the word does not pass.

## Bare site

The bare site `en.wiktionary.org` is allowed in a reply. No slash follows its ending, so it is not a common path.

## Code

Code in a reply is exempt. An address may stand there without its scheme.

## Misplaced separator

The check asks only whether the separator is there, and not where. `en.wiktionary.org/wiki/://` therefore passes, although it has no scheme at the beginning. This is a false pass.

## Missing scheme

If an agent has to use an address whose scheme is missing, it can only assume one. It mentions this assumption, so that nobody takes the scheme for a part of what was given.
