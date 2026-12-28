A reader is a person or an [agent](/agents) that understands a text.

# Etymology

*Reader* goes back to [Old English](https://en.wiktionary.org/wiki/reader), where it was made from the word for *read* and a suffix. *Read* itself goes back to a word that could mean [*to interpret*](https://en.wiktionary.org/wiki/read). Today, *reader* does not always stand for somebody who interprets.

# Dictionary

In the dictionary, a reader can be a [person who reads or a device that reads](https://en.wiktionary.org/wiki/reader). It can also be a [book for learners](https://dictionary.cambridge.org/dictionary/english/reader). The person is the nearest sense, but here an agent can be a reader, too. The device and the book are not meant.

What decides is whether the text is understood, and not everybody who uses the word asks for this.

# Usage

## Program

In the programming language Go, a reader is something from which a program gets [bytes](https://pkg.go.dev/io), which are small units of data. This is another meaning, because nobody has to understand the bytes.

## Language

Clojure is a programming language, too. Its reader turns a text into [forms](https://clojure.org/reference/reader), the pieces of which a program is made. This is still another meaning, because the text is only taken apart.

## Education

For people who teach reading, the goal is [comprehension](https://www.readingrockets.org/reading-101/reading-and-writing-basics/reading-comprehension), the understanding of what is read. This is the meaning here.

# Understanding

To understand a text is to know what it says. This can also be true of a single passage, which is a piece of a text. A person can understand a passage, and so can a machine, such as an agent.

# Agent

An agent can work with a language model, a program that has learned from many texts how words are used. With it, the agent can understand a text.

The example is an agent that reads the text of the folder `game/interrupt`. The text is written in Markdown, a simple way to mark headings and links. The agent's [principal](/agents/principal), for whom it acts, has a question about one passage.

# Kick

The passage is about Kick, an [interrupt](/game/interrupt) in a [game](/game). With it, the [hero](/game/hero) stops the [cast](/game/cast) of an [enemy's](/game/enemy) [spell](/game/spell).

A lockout follows, a time in which the enemy cannot use the school of the stopped spell. A school is a group of spells. If the spell belongs to fire, fire is locked out, but frost is still possible.

All this can be passed on without being understood.

# Copy

A program can copy the file with the passage. The copy has the same bytes, but the program has not understood what a lockout is. It is the same when somebody repeats the passage word for word. The repetition shows no understanding, so something else has to show it.

# Question

The principal asks a question about the same text: “What can the enemy still cast during the lockout?” The agent answers in its own words: “Kick has locked out fire, so a spell from another school still works, for example frost.”

## Evidence

The evidence for the answer is the passage about the lockout. The agent can point to it, and the principal can check whether it says the same.

## Guess

The agent may have prior knowledge of the game. An answer that comes only from there is a guess about the text, even if it happens to be right. So the agent looks for the passage first, and sometimes there is none.

# Silence

A text is silent about a question if it contains no answer to it. The text about the interrupt speaks of the button for Kick, but not of its color. If the principal asks for the color, the agent says that the text does not name it. Any color would be a guess.

A single answer does not always show whether it was guessed.

# Comparison

The principal can put the same question to several readers and compare what they say. The readers are independent, so each one answers separately and does not see the other answers.

If they agree, this is evidence that the text says what they have understood. It is not a proof.

If they disagree, the difference leads to a passage. One reader may say that frost is possible, and another that no spell is. Then the principal looks at the passage about the lockout and asks what could be misunderstood there.

# Stranger

A stranger is a reader who does not know the subject yet, here the game. For them, *school* is an unknown word in this sense. So the text explains it at its first use. Without the explanation, a stranger cannot tell what is locked out.

# Writer

The writer is the agent that writes the text, and it may have left out what a school is. It knows only what the folder says, because it does not see the conversation. If a [name](/language/name) is missing in the folder, the writer's knowledge has a gap, and the text can have the same gap.

## Repair

For the repair, the missing name is added to the folder. Then a new writer writes the text again, and it can be passed on.

# Next reader

The next reader gets the text from an earlier one. Often this is only a selected passage, such as the one about the lockout, and the rest is unseen. So the passage comes with a [link](/web/link) to its source, `game/interrupt`.

A later reader may have only a memory of the passage. With the link, they can go back and read what it really says.
