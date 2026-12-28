Vision is the ability of an agent or a program to say what can be seen in a picture.

# Dictionary

In the dictionary, vision is the [ability to see](https://en.wiktionary.org/wiki/vision). Computer vision is the field in which a computer gets its information [from pictures](https://en.wikipedia.org/wiki/Computer_vision). The sense chosen here combines the two: seeing by means of a picture. A vision can also be something in the [imagination](https://dictionary.cambridge.org/dictionary/english/vision) or an idea of the [future](https://dictionary.cambridge.org/dictionary/english/vision). These two senses are not meant.

The word with the nearest sense is [*sight*](https://en.wiktionary.org/wiki/sight). Sight needs no picture, but vision in the sense chosen here always starts from one.

# Etymology

*Vision* goes back to a [Latin word for seeing](https://en.wiktionary.org/wiki/vision).

# Usage

Other people use the word as well, and not all of them think of a picture.

## Eye

For living beings, vision begins with the [light that reaches the eye](https://en.wikipedia.org/wiki/Visual_perception). This is close to the sense chosen here, but the eye looks at the things themselves and not at a picture of them.

## Computer

In computing, the word stands for work with [digital images](https://en.wikipedia.org/wiki/Computer_vision), which are pictures stored as numbers. This is the sense chosen here.

## Game

In the game Dungeon Crawl Stone Soup, the [line of sight](https://dcss.roguelikes.gg/wiki/Line_of_sight) decides what can be seen from a place. This is another sense, because the game works it out from the places and not from a picture.

## Organization

An organization can write down in a [vision statement](https://en.wikipedia.org/wiki/Vision_statement) what it wants to be in the future. This is another sense, because nobody can see the future in a picture.

# Picture

The example is a picture of a window in which a [game](/game) is running. It shows a [hero](/game/hero) and an [enemy](/game/enemy), and a green bar stands for the enemy's [health](/game/health). An [agent](/agents) looks at the picture for its [principal](/agents/principal), and a program looks for the green bar.

## Only source

The picture is the only source for what the agent reports as seen. What it merely expects to be there is not seen.

## Place

An observation names its place in the picture, for example the bar above the enemy. So somebody else can look at the same place and check it.

## Other source

The agent may also know something from another source, for example from a text about the game. It reports this separately, so that nobody takes it for something seen in the picture.

## Map

For a program, the picture is a map of pixels, the small dots that make it up. Each pixel has a place and a colour.

# Capture

A capture is the making of a picture of what the screen shows. It can take in more than the task needs, so the agent begins with the way that shows the least.

## Saved picture

A picture that has already been saved is the first choice. If it answers the question, no new capture is needed.

## Window

If a new picture is needed, the agent captures only the window that matters. This is the minimum, and in the example it is the window of the game.

## Whole screen

A picture of the whole screen can contain private data, such as a message in another window. The game alone is no reason to capture it.

## Recording

To record the screen, a program needs a permission. On a Mac, the principal can see and change in the settings [which apps may record the screen](https://support.apple.com/guide/mac-help/control-access-to-screen-and-system-audio-recording-mchld6aa7d23/mac).

# Colour

```rust
green > threshold
```

This [statement](/language/statement) says whether a pixel counts as green. `green` is the amount of green in the pixel, from 0 for none to 1 for the most. `threshold` is the limit, here 0.5. The sign `>` means “more than”, so the answer is a yes or no.

## Above

A pixel with a green of 0.75 is above the threshold, so the answer is yes.

## Equality

A pixel with a green of exactly 0.5 is equal to the threshold and not above it. So the answer is no.

## Neighbour

The statement looks at one pixel alone. A comparison with the neighbour shows the contrast, which is how much the two differ. At the edge of the bar, the contrast is high if the background has another colour.

# Screen

A program can measure what is on the screen, for example how many pixels wide the green bar is. Such a measurement depends on how the screen shows the game.

## Scale

The scale says how large something is shown. At a larger scale, the same bar covers more pixels. So a width in pixels can be compared only with one at the same scale.

## Brightness

If the same picture is darker, its pixels have less green. A pixel of the bar can then fall below the threshold, although the bar is still there.

## Second program

A second program can measure the same screen. The two results can be compared only if both programs answer the same question. If one looks for the whole bar and the other for its green part, a difference does not show a mistake.

# Cover

One thing in a picture can cover another. The picture then shows only the thing in front.

## Overlap

An overlap is the place where two things lie one above the other. If another window lies over part of the game, it can hide the green bar.

## Unseen

What is covered is unseen, and what is unseen is unknown. The agent says so and does not fill the gap with a guess.

## Absence

If no green bar can be seen, it is uncertain whether there is none. It may be covered. So “not seen” does not mean “not there”.

# Mark

A mark shows where something really is in a picture. In the example, it surrounds the green bar. The answer of the program is compared with it.

## Hand

A person sets the mark by hand, before the program gives its answer. Otherwise the answer could influence the mark.

## Found

The bar is found if it has a mark and the program reports it at this place.

## Missed

The bar is missed if it has a mark but the program does not report it.

## False alarm

A false alarm is a report at a place without a mark. The program has then taken something else for the bar, for example a green meadow.

## Tuning

Tuning means changing the program until its answers fit the marks better, for example with another threshold. The pictures used for this are excluded from the final comparison, because the program has already been fitted to them.

## Held-out picture

A held-out picture is one that was kept away from the tuning. It shows whether the program also works on a picture that played no part in its making.

## Shared error

The [processor](/computer/processor) and the [graphics card](/computer/graphics-card) can both calculate the statement. If their answers agree, both can still be wrong, because they share the error of the same line. Only the comparison with the mark can show it.

# Approval

An approval is the principal's yes, in their own words and before the step. An [effect](/agents/effect) is a step that needs this yes.

## Installation

If an agent installs a program that captures or examines pictures, this is an effect.

## Permission change

If an agent allows a program to record the screen, it changes a permission. This is an effect as well.

## Merge

The merge of a text about vision accepts the text. It approves neither an installation nor a change of a permission.
