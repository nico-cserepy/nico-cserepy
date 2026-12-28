A frame is a single picture, or another unit, whose border settles what belongs to it and what does not.

# Dictionary

In the dictionary, a frame can be a [single picture](https://en.wiktionary.org/wiki/frame) of a film or a video. This is the sense chosen here, and the text extends it to other units with a border.

A frame can also be the [border around a picture](https://dictionary.cambridge.org/dictionary/english/frame) or the [structure that holds up a building](https://dictionary.cambridge.org/dictionary/english/frame). To frame somebody means to [put false blame on them](https://en.wiktionary.org/wiki/frame). These three senses are not meant.

The word with the nearest sense is [*window*](https://en.wiktionary.org/wiki/window). In the programming language Rust, a window is a [view that moves along a row of values](https://doc.rust-lang.org/std/primitive.slice.html). A frame does not move, because its border is fixed.

# Etymology

*Frame* goes back to [Middle English](https://en.wiktionary.org/wiki/frame), where it meant a structure or a plan.

# Usage

Other people use the word as well, and only the first example has the sense of a picture.

## Film

In a film, a frame is one of the many [still pictures](https://en.wikipedia.org/wiki/Film_frame) that make up the moving one. This is the sense chosen here.

## Ethernet

Ethernet is a technique that connects computers in a network. There a frame is a [unit of data with a checksum](https://en.wikipedia.org/wiki/Ethernet_frame), a number that helps the receiver to notice errors. It is not a picture, but it is a unit with a border, too.

## Linguistics

In linguistics, a frame is the [knowledge that belongs to a word](https://en.wikipedia.org/wiki/Frame_semantics_(linguistics)). Whoever understands *sell* also knows what belongs to a sale. This is another sense, and it is explained under “Event”.

## Pandas

Pandas is a set of tools for working with data. Its [DataFrame](https://pandas.pydata.org/docs/reference/api/pandas.DataFrame.html) is a table with rows and columns. This is another sense, too, and it is explained under “Row”.

# Picture

The example is a video of a [fight](/game/fight) in a [game](/game) between a [hero](/game/hero) and an [enemy](/game/enemy). Each frame is one picture of this video.

## Whole

The picture counts as one whole. Hero, enemy and ground are parts of it, but together they are a single unit.

## Border

The border runs around the picture. What lies inside belongs to the frame.

## Outside

What lies outside the border is excluded. If the enemy is not in the picture, the frame does not say where it is.

## Second picture

A single picture shows no change. Only a second one shows that the hero has moved or that the enemy has lost [health](/game/health).

# Boundary

A boundary is the border of a unit. It can lie in space, like the edge of a picture, or in time.

## Fight

A fight has its boundary in time. It has a start, the first action of one side against the other, and an end, when one side is defeated or escapes.

## Unit

Without a border, nobody can say where one unit stops and the next begins. So the border is what makes something a unit.

## Question

Where the boundary lies is a question that has to be answered before anybody counts. If two people count the blows of a fight but let it end at different moments, they can get different numbers, although neither has miscounted.

# Step

```rust
(seconds * 60.0).floor()
```

A step is a short stretch of time, and in a video each frame stands for one. This [statement](/language/statement) gives the number of the frame that is shown at a certain moment. `floor` rounds down to a whole number, because a frame stays until the next one comes.

## Video

`seconds` is the time since the start of the video, and 60 is the rate, the number of frames per second of playback. After 2.51 seconds, the calculation gives 150.6, so the frame number is 150.

## Start

The count starts at zero. The first frame has the number 0, so the one with the number 150 is the 151st.

## Same number

Two events with the same frame number count as simultaneous. The video does not show which of them came first.

## Longer step

If each step is longer, more events fall into the same one. A blow and the answer to it can then be merged in a single frame, as if they had happened together.

## Game

The game has a clock of its own, separate from that of the video. So the frame number says where something is in the video, and not at which step of the game it happened.

# Screen

On a screen, a frame can also be a part of what a program shows, such as a window or a button in it.

## Parent

A frame can contain another one. The outer frame is called the parent, and the inner one is the child. If the window contains a button, the window is the parent. A program can hide it.

## Child

If the parent is hidden, the child disappears with it. The button is then gone from the screen, although nobody has hidden the button itself.

# Row

A data frame is a table, and each of its rows is a unit.

## Case

A row stands for one case, and the columns say what is known about it. In a table of fights, each row is one fight. One column can hold the duration, and another the health that the hero has left.

## Length

All columns have the same length. So each fight has a place in every column.

## Sort

When the table is sorted, the entries of a row move together. If the shortest fight comes first, its health comes with it. If only one column were sorted, the health of one fight would stand beside the duration of another.

# Event

An event can have a frame as well. This consists of the parts that belong to such an event, whether or not somebody mentions them.

## Sale

The typical case is a sale. It has a seller, a buyer and a price. [Reification](/language/reification) turns the verb *sell* into the noun *sale*. The sale is then a thing of its own, and each part can be connected with it.

## Short sentence

A short sentence can omit parts. *It has been sold* names no seller, no buyer and no price. The sentence is correct, and the frame shows what it leaves out.

## Agent

An [agent](/agents) can compare a request with the frame of the event. If a part is missing, for example the price, the agent asks its [principal](/agents/principal) for it and does not guess.
