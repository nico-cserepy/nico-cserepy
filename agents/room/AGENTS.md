A room is a closed workplace in which a fresh [agent](/agents) writes one text and sees only what has been selected for it.

# Etymology

*Room* goes back to an Old English word for [space](https://en.wiktionary.org/wiki/room).

# Dictionary

In the dictionary, a room can be a [space or a chamber](https://www.merriam-webster.com/dictionary/room). It can also be a [separate part of a building](https://en.wiktionary.org/wiki/room). This last sense is the nearest, because the room here is separate, too. But it is not part of a building, and what it keeps apart is information.

# Usage

Other people also use the word for things that have no walls.

## Chat

Matrix is a standard for chat. There a room is a place for [events](https://spec.matrix.org/latest), such as messages. This is close to the sense chosen here, but a chat room is made for conversation, and the room here keeps conversation out.

## Sockets

A socket is one end of a connection between two programs. In Socket.IO, a library for such connections, a room is a [channel](https://socket.io/docs/v4/rooms) that sockets can join. This is another meaning, because the channel connects many, and the room here separates one from the rest.

## Database

On Android, Room is the name of a [library](https://developer.android.com/training/data-storage/room) through which an app uses the database SQLite. This is another meaning, too, because nobody writes a text there.

# Writer

The agent in the room is called the writer. It is fresh, which means that it begins without any knowledge of the earlier work.

## Example

The example is a [proposal](/agents/proposal) about the word [*check*](/agents/check). An agent has chosen the [names](/language/name) in the folder `agents/check` for its [principal](/agents/principal). Now the writer has to turn these names into a text.

## Conversation

The principal and the agent have talked about the word. The writer does not know this conversation. If a wish has not become a name, the writer cannot take it into account.

## Memory

The writer has no memory of other work, either. So anything else that it knew about the proposal would have to reach it from outside.

# Door

```rust
!tools && !network && !history
```

The door stands for every way in which something could still get into the room. This [statement](/language/statement) says whether it is closed. The sign `!` means “not” and `&&` means “and”, so all three ways have to be missing.

## Tools

With a tool, the writer could open a file or carry out a command. Without one, it cannot look for anything outside the room.

## Network

A network would lead to the web. Without it, the writer cannot open the page behind an address. It has only the address itself, if this is among the names.

## History

The history is the record of what came before. It would tell the writer what a fresh agent does not know. Since the door is closed to all this, whatever the writer needs has to be in the room from the beginning.

# Tree

A tree is the content of all the files and folders at one moment. The tree for the room is put together before the writer begins.

## Branch

It starts with the branch `next`, a line of work that contains the accepted texts and the open proposals. A [join](/git/join) has put them together there. So the writer can also see words about which nobody has decided yet.

## Guide

The guide is the text of the folder `agents`. It is in the tree as well and tells the writer how a text is written here.

## Target

The target is the folder that needs a text, in the example `agents/check`. Its names come from a [commit](/git/commit), which is one recorded version.

## Overlay

The commit of the target is laid over the tree. So the target has exactly the names of this version, even if the branch `next` contains others.

## Child word

A child word is a word whose folder lies inside the target. The overlay preserves it. The tree is then complete, but not everything in it is meant for the writer.

# Entry

```rust
regular && !hidden && !front_page && !target_text && (empty || other_text)
```

An entry is a single item in the tree. The statement says whether it gets into the room. The sign `||` means “or”. The first four conditions keep something out, and the brackets say what the rest has to be.

## Link

`regular` is true for an ordinary file. A link is an entry that only points to another file, so it is left out.

## Hidden

An entry is hidden if a part of its path begins with a dot. Such an entry is left out, too.

## Front page

The front page is the `AGENTS.md` in the root, the top folder. It is about the whole dictionary and not about a single word, and it does not get into the room.

## Target text

The target may already have a text, in the example `agents/check/AGENTS.md`. The writer does not get to see it. So the new text comes from the names and not from an older version.

## Name

`empty` is true for a file without content. Such a file says something only through its name, and these names are what the writer works from.

## Other text

`other_text` is true for the text of another folder. With it, the writer can see what a neighbouring word means. Apart from these texts, no file with content gets in. Names and texts are thus all that the writer has for its reply.

# Reply

```rust
complete && !tool_use && separated && stops == 0
```

The reply is what comes out of the room. The statement says whether it can be used. `tool_use` would mean that the writer has called for a tool, although there is none in the room. The sign `==` means “is the same as”.

## Text

The text comes first, and nothing stands before it. In the example, it is the page about the check.

## Separator

After the text comes a line with three hyphens, `---`. `separated` is true if this line is there. It shows where the text ends.

## Doubt

After the separator, the writer says what is in doubt, for example a name that can be understood in two ways. This part is for the agent that asked for the text and does not belong to the page.

## Completion

`complete` is true if the writer has finished its reply. A reply that breaks off in the middle is not used, even if its beginning is good.

## Safety stop

A safety stop is an interruption for reasons of safety. `stops` is the number of these interruptions, and it has to be zero. If the number is unknown, the reply is refused as well. But even a reply that passes all this can contain something that is not meant for others.

# Privacy

```rust
!private_input && !private_output
```

The input is what goes into the room, and the output is what comes out. The statement says whether both are free of private content.

## Secret

A [secret](/agents/secret) is something that only its owner and the chosen readers may know. It can stand in a name and so be in the input. It can also stand in the text or among the doubts, and then it is in the output.

## Stop

If something private is found on either side, the work stops. If nothing is found, the text can go into the proposal, where the principal reads it and may want something to be different.

# Revision

A revision is the way from such a wish to a new text.

## Hand edit

A hand edit would change a sentence directly in the text. It is refused, because the text would then say something that is not in the names.

## Name

Instead, the agent changes a name in the folder. In the example, this is a name in `agents/check`.

## Fresh writer

Then a fresh writer writes the whole text again. It sees the changed name but neither the earlier text nor the wish behind the change.
