A feed is a series of entries from one source that keeps growing, so that whoever follows it can get each new entry.

# Dictionary

In the dictionary, a feed can be a [stream of updates](https://www.merriam-webster.com/dictionary/feed). This is the sense chosen here.

## Nearest sense

Two other things are close to a feed. A gift is given once, and a feed goes on. A store has a stock, from which people take what they need. A feed brings what is new.

## Other sense

Feed is also [food for animals](https://en.wiktionary.org/wiki/feed), and a feed can be the [supply of material to a machine](https://www.merriam-webster.com/dictionary/feed). These two senses are not meant.

# Etymology

*Feed* goes back to the Old English [*fedan*](https://en.wiktionary.org/wiki/feed), which means *to give food*.

# Usage

Other people use the word as well, or have something that belongs to a feed.

## Atom

Atom is a format for feeds on the web. In its standard, a feed is made up of [entries](https://www.rfc-editor.org/rfc/rfc4287.html). This is the same sense as here.

## File

A file can grow like a feed. On a Mac, a [kernel queue](https://developer.apple.com/library/archive/documentation/Darwin/Conceptual/FSEvents_ProgGuide/KernelQueues/KernelQueues.html) can tell a program that a file has changed. It supplies only this message and not the new content, so it is not a feed in the sense chosen here.

## Printer

For a printer, a [line feed](https://en.wikipedia.org/wiki/Newline) is the sign that moves the paper on by one line. This is another sense, because the paper moves and no entry arrives.

# Supply

The example is a website that publishes articles and has a feed. Each new article becomes an entry. The reader is the program or the [agent](/agents) that follows the feed.

## Repeated entry

The same entry can arrive more than once. The reader has to expect this, so that it does not take a repeated entry for a new one.

## Interruption

An interruption is a time in which the supply has stopped although it should go on. To the reader, it can look as if there were simply nothing new. So an interruption leads to an alert.

## Closed app

Polling means asking again and again whether there is something new. While the app is closed, there is no polling.

# Change

A change is whatever is new in the feed. There are two ways in which the reader can learn of it.

## Notification

A notification is a message that something has changed. It is the first choice, because the reader does not have to ask when there is nothing new.

## Clock

If there is no notification, a clock can say when it is time to look. This needs a standing request, which is one that holds until it is withdrawn. So nobody has to repeat it each time.

## Agent

An agent installs nothing for a feed without approval, not even a program that would bring the notifications. An installation is an [effect](/agents/effect), so it needs the yes of the [principal](/agents/principal).

# Copy

The reader keeps a copy of what it has received. For each entry, the copy also says which version it is. If the website corrects an article, the reader can tell the new version from the old one.

## Conditional request

A conditional request asks for the feed only if it has changed. If there is no change, the reply has an empty body, which means that it comes without content. The reader then goes on using its copy.

## Entity tag

An [entity tag](https://www.rfc-editor.org/rfc/rfc9110.html) is a label that the source gives to one version of the content. The reader sends the label of its copy with the request. If the source still has the same label, the content is unchanged.

# Line

```rust
seen + new.iter().rposition(|byte| *byte == b'\n').map_or(0, |last| last + 1)
```

A feed can also be a file to which a program keeps adding lines. The [statement](/language/statement) says up to which byte the reader has finished. A byte is one of the small units that a file is made of.

`seen` is the number of bytes that were finished before, and `new` holds the unread bytes. `rposition` searches them from the end for `\n`, the sign that ends a line. The places are counted from 0, so `last + 1` is the number of bytes up to and including this sign.

## Partial line

The program may still be writing the last line. Then the end of the line is missing, and the statement does not count this part. It is left for the next read. If the unread bytes contain no end of a line at all, 0 is added, and `seen` stays as it was.

# Log

A log is a record to which a line is added for each event. So it can be read as a feed, but its lines do not always come at once.

## Fight

In a [fight](/game/fight) between a [hero](/game/hero) and an [enemy](/game/enemy), the lines of the log are delayed. The log then shows an earlier moment and not the present one.

## Later study

For a later study of the fight, the delay does no harm. For a decision during the fight, the same line comes too late.

# Row

The reader turns an entry into rows, and each row holds a single fact. It has five parts:

- `item` is what the row is about, such as an article.
- `property` is what is said about it, such as the title.
- `value` is what the property is, here the words of the title.
- `source` is where the fact comes from, here the website's feed.
- `time` is the time that belongs to the fact.

# Save

The reader saves the rows together with its position, which is the place in the feed up to which it has read.

## Single transaction

A transaction is a group of changes of which either all are made or none. The rows and the position are saved in a single one. If the program crashes in the middle, neither of the two is saved, so they still fit together.

## Restart

After a restart, the reader goes on from the saved position. If only the position had been saved, the rows would be lost. If only the rows had been saved, the same rows would come a second time. With both in one transaction, there is no loss and no duplicate.
