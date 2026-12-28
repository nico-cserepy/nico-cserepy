A protocol is a set of rules that says who may send which message next and what each message means.

# Dictionary

In the dictionary, a protocol is a set of [rules for communication](https://www.merriam-webster.com/dictionary/protocol) between computers, or of [rules for the exchange of data](https://en.wiktionary.org/wiki/protocol). This is the sense chosen here.

## Nearest sense

Two words are close to it. A *format* says how a single message is built, but not who sends the next one. A *contract* contains a promise. A protocol only settles how a promise is made and understood.

## Other sense

A protocol can also be the [official record](https://en.wiktionary.org/wiki/protocol) of a negotiation between states, or the [rules of formal conduct](https://www.merriam-webster.com/dictionary/protocol), for example among diplomats. These two senses are not meant.

# Etymology

*Protocol* goes back to a [Greek word](https://en.wiktionary.org/wiki/protocol) for the first sheet that was glued to a scroll. The word for *glue* is still in it.

# Usage

Other people use the word for different kinds of rules, and some have another word for a similar thing.

## Web

The standard for web addresses calls the first part of an address the [scheme](https://www.rfc-editor.org/rfc/rfc3986.html), for example `https`. The part “Scheme” below explains it.

## Payments

AP2 is a protocol for payments that an [agent](/agents) makes for somebody. In it, a [mandate](https://ap2-protocol.org/ap2/specification) records what the agent may buy.

## Agora

Agora is a protocol with which agents talk to each other. They can also use [plain language](https://arxiv.org/abs/2410.11905) there, so not every message needs a fixed form.

## Rust

Rust is a programming language. In it, a [keyword](https://doc.rust-lang.org/reference/items.html) such as `fn` shows what kind of thing is being defined, here a function. Rust does not call this a protocol, but the keyword also tells how to read what follows.

# Turn

```rust
sender == expected && offered.contains(&answer)
```

The example is a client and a server that exchange messages. The client is an agent that orders something for its [principal](/agents/principal), and the server belongs to the seller. After each [token](/language/token) that has been sent, the protocol says who the next sender is and which messages are allowed.

## Offer

The server begins with an offer, a list of the versions of the protocol that it knows, for example `1` and `2`. In the line, this list is `offered`.

## Answer

Now it is the client's turn, and its answer has to be one of the offered versions. The line says yes if both parts are true: the message comes from the expected sender, and the list contains the answer. The sign `&&` means “and”. The single `&` only lets Rust look at the answer.

## Grammar

A [grammar](/language/grammar) can say that every whole number is a valid name for a version. Then `3` is valid, too. But the server has not offered it, so the protocol refuses it. The grammar looks at the message alone, and the protocol also looks at what came before.

## History

A history is the record of the messages that were really sent. If the client chose `2`, the history does not show that `1` was allowed as well. So nobody can read the whole protocol from one history.

# Continuation

```rust
continuations.iter().any(|tail| tail.is_empty())
```

A prefix is the part of an exchange that has already taken place. Its continuations are all the ways in which the rest can follow. The line asks whether the exchange may stop here. It says yes if at least one continuation, called `tail`, is empty.

## Optional stop

An empty continuation allows the stop but does not demand it. If there are others beside it, the client and the server may also go on.

## Invalid prefix

If there is no continuation at all, not even an empty one, the prefix is invalid. This happens when the client answers `3`. The line then says no. It also says no after the offer, but there the prefix is valid, and only the answer is still missing.

## Same choices

Two prefixes can be different and still leave the same choices for the rest. Then the same rule holds after both, and the protocol needs to state it only once.

# Agreement

```rust
local_hash == remote_hash
```

A protocol works only if both sides follow the same rules. Each side calculates the [hash](/git/hash) of its rule text, a number that depends on the content. The line compares the client's own hash with that of the other side. If they are equal, both have the same rules.

## Same label

A label such as “version 2” is not enough for this. Two different files can have the same label, and then each side follows other rules without noticing it. The hash shows the difference.

## Changed rule

If one side changes a rule, its text has a new hash. The old agreement does not cover the new text, so the two sides need a new one.

## Strangers

Two agents that are strangers have no common rules yet. So they begin in plain language.

## Repeated message

If the same kind of message is repeated again and again, a short rule can take the place of long sentences. The two agents agree on it and then use it.

## Return

If one side refuses the protocol, both return to plain language. The refusal ends the use of the rule, and the conversation can go on.

# Beginning

The first sign of a text can tell how the rest is to be read. Then the receiver knows this before the rest arrives.

## Message

A message begins with a command. This is the word that says what the receiver should do with the rest.

## File

With a file, the ending of its name does this work. For example, `.md` says that the content is written in Markdown.

## Path

```rust
path.split_once('/').is_some_and(|(first, _)| first == expected_folder)
```

A path begins with its first folder. The line divides the path at the first slash and asks whether the part before it is the expected folder. If `web` is expected, the answer for `web/protocol` is yes. For a path with no slash it is no.

# Scheme

The scheme is the part of an address that names the protocol. It comes first, before the separator `://`. In `https://www.rfc-editor.org/rfc/rfc3986.html` it is `https`. In prose, the whole address is the target of a [link](/web/link), so the reader sees only the words on which the link lies.

## Reply

```rust
!common_path || word.contains("://")
```

This line looks at one word of an agent's reply. The sign `!` means “not” and `||` means “or”. So the answer is yes if the word has no common path or if it contains the separator.

Code is exempt from this rule. A bare site such as `en.wiktionary.org` is allowed, because no slash follows its ending.

## Common path

```rust
[".com/", ".org/", ".net/", ".edu/", ".gov/", ".io/", ".ai/", ".dev/", ".host/"].iter().any(|end| word.contains(end))
```

`common_path` is true if the word contains one of these nine common endings of a site with a slash directly after it. `www.rfc-editor.org/rfc/rfc3986.html` contains `.org/`, so it needs a scheme. The line does not notice an address with a different ending.

## Misplaced separator

The line for the reply asks only whether the separator is somewhere in the word. In `www.rfc-editor.org/://rfc` it is in the wrong place, and the answer is still yes. This is a false pass.

## Missing scheme

If an address comes without a scheme, the agent has to assume one. It mentions this assumption, so that a mistake can be noticed.

# Promise

Some messages do more than inform. With an order, the client promises a payment. The protocol makes sure that both sides understand the order in the same way.

## Last message

The exchange ends with the last message, but the promise is still binding after it. So the agent needs the principal's approval before it sends the order.

## No permission

A protocol gives messages a shared meaning, but it gives no permission. That an order is allowed as the next message does not mean that the principal wants it.

## Undecided

If the principal has not decided yet, the agent asks first and makes no promise until then.

## Format

The format of the messages is the agent's choice. It promises nothing to anybody, so the agent need not ask about it.

# Mandate

A mandate is a permission in which the principal says what an agent may buy. The principal reviews it and then signs it. The signature shows that the permission comes from the principal.

## Content

The mandate names the item and the seller. It also has a price limit and an expiry, the time after which it no longer holds.

## No card

The agent does not get the principal's card. It has only the mandate, so it cannot pay for just anything.

## Single use

A mandate holds for one purchase. It holds for several only if it explicitly says so.

## Outside the limit

If the purchase is outside a limit, for example because the price is too high, the agent does not buy. It asks the principal.

## Unknown limit

If nobody can tell what a limit allows, the answer is a refusal. An unknown limit does not count as no limit.
