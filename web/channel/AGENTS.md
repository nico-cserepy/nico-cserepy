A channel is a path on which messages go from a sender to a receiver, and it stays open for further messages.

# Dictionary

In the dictionary, a channel is a [path for communication](https://www.merriam-webster.com/dictionary/channel) or a [path for data](https://en.wiktionary.org/wiki/channel). This is the sense chosen here.

## Nearest sense

The word with the nearest sense is *message*. A message is delivered a single time. The channel is the path that it takes, and other messages can follow on the same path.

## Other sense

A channel can also be the [bed of a river](https://en.wiktionary.org/wiki/channel). This sense is not meant.

# Etymology

*Channel* goes back to the Latin [*canalis*](https://en.wiktionary.org/wiki/channel), which means a groove.

# Usage

Other people use the word as well, and not all of them mean the same by it.

## Video

YouTube is a website for videos. There a channel is the place for somebody's [uploads](https://support.google.com/youtube/answer/1646861), which are the videos that they have put on the site.

## Chat

Slack is a program in which people write to each other. There a channel is a shared place for the messages about [one topic](https://slack.com/help/articles/360017938993-What-is-a-channel). So the word stands for the place where people talk, and not only for the path.

## Rust

Rust is a programming language. There a channel has [a sender and a receiver](https://doc.rust-lang.org/std/sync/mpsc/fn.channel.html), as it does here. Both are parts of a program. The part “Pair” below shows them in a line of Rust.

# Ends

A channel has two ends. The example is an [agent](/agents) that puts texts on the web and another agent that reads them there. The first is the sender, and the second is the receiver.

## Open

As long as the channel is open, delivery can be repeated. The sender adds a second text, and the receiver finds it in the same way as the first.

## Closed

If one end is closed, nothing is delivered. This happens when the receiver no longer looks at the place where the texts lie. The sender can still write, but no text arrives.

# Message

The message is what goes through the channel, in the example one of the texts. Its medium, the form in which it is sent, is text only.

A picture has no passage, which is a piece of text that a [reader](/language/reader) can point to. If the receiver takes an answer from a picture, it cannot name the words that support it. So whatever matters in a picture has to be said in words.

# Address

The address says where the message lies. The receiver has to find it there without help from the sender.

## Likely path

An agent that looks for something tries a likely path first, one that fits the name of the thing. So the sender puts the text where such an agent would look.

## Unread guide

A guide can explain where everything lies, but it may remain unread. So the address has to make sense without it.

## Fresh agent

A fresh agent knows nothing about the work so far. It gets a question and has to find the answer in the texts. If it succeeds, the address is good enough for others, too. If it does not, the text may be right and still lie in the wrong place.

# Repository

A repository is a place where Git keeps a project with all its versions. If it is [public](/web/publication), it can be a channel: the sender adds a text, and everybody can read it.

## Front page

The front page is the [page](/web/page) that a visitor to the repository sees first. What stands there is found without a search.

## Folder list

A folder list is a page that shows what lies in a folder. A crawler is a program that visits pages for a search engine. GitHub has [rules for crawlers](https://github.com/robots.txt), which say what pages they may visit. So the sender cannot count on a search engine to find a text that is reached only through folder lists.

## Clone

A clone is a copy of the whole repository. With it, the receiver has every folder and needs no crawler. But to make a clone, the receiver must already know the address of the repository.

# Registry

A [registry](/git/registry) is a store on the web from which programs fetch what they need. It can be a channel, too, but mainly for a receiver that knows what to ask for.

## Known name

Whoever knows the name of a thing in the registry can ask for its [list of tags](https://github.com/opencontainers/distribution-spec/blob/v1.1.1/spec.md). A tag is a label, for example for one version. Without the name, this question cannot be asked.

## Source page

An image is a program packed together with what it needs to run. The source page is the page of the project from which the image was made. The name of the image belongs on this page, so that a reader who does not know it yet can find it there.

# Stranger

A stranger is a receiver who does not know the sender yet. A channel that works for acquaintances may not reach any strangers.

## Followers

Followers are people who have chosen to receive everything that a sender publishes. A further message to them reaches the same audience again. Whoever wants to reach strangers needs a channel with a new audience.

## First sentence

A stranger begins with the first sentence and has no other reason to go on reading. So this sentence says what the thing is, and it needs no knowledge of the sender.

# Pair

```rust
{ let (sender, receiver) = std::sync::mpsc::channel::<&str>(); drop(receiver); sender.send(message).is_err() }
```

In Rust, a channel is made as a pair of a sender and a receiver. This [statement](/language/statement) is a test of what happens when the receiver is closed. It makes the pair, removes the receiver and then tries to send a message.

## Dropped receiver

`drop` removes the receiver, so nobody can get the message any more. Sending it therefore leads to an error, and `is_err()` asks whether there was one. Here the error is expected: if it comes, the answer is yes and the test has succeeded.

## Message

`message` is the text that is sent. The type of a value says what kind of value it is, and `&str` is a type for text. So this channel takes text and nothing else.

## Order

The pair has a single sender. If it sends several messages, they arrive in the order in which they were sent. So the receiver need not sort them.
