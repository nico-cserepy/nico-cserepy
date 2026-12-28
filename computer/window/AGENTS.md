A window is a limited part of a screen, a row or a stretch of time, and through it one can see or use only what lies inside.

# Dictionary

In the dictionary, a window can be an [area on a screen](https://dictionary.cambridge.org/dictionary/english/window), a [limited range](https://en.wiktionary.org/wiki/window) of something longer, or a [limited time](https://en.wiktionary.org/wiki/window) in which something is possible. These three senses are chosen here. A window can also be an [opening in a wall](https://dictionary.cambridge.org/dictionary/english/window), and this sense is not meant.

The word with the nearest sense is [*frame*](https://dictionary.cambridge.org/dictionary/english/frame). A frame is the border around something, while a window is what lies inside the border.

# Etymology

*Window* goes back to the Old Norse [*vindauga*](https://en.wiktionary.org/wiki/window), which means *wind eye*.

# Usage

Other people use the word as well, and not all in the same sense.

## Spaceflight

In spaceflight, a [launch window](https://en.wikipedia.org/wiki/Launch_window) is the time in which a rocket has to start in order to reach its goal. This is one of the senses chosen here, a limited time.

## TCP

TCP is a set of rules for sending data over a network. Its window is the [range of bytes](https://www.rfc-editor.org/rfc/rfc9293) that the receiver is ready to accept. A byte is a small unit of data. This is a sense chosen here, too, because the window is a limited range.

## Signal

In the processing of signals, a [window function](https://en.wikipedia.org/wiki/Window_function) gives each value a weight, which says how much the value counts. This is another sense, because the word stands for the weights and not for the part that is looked at.

# Screen

The example is an [agent](/agents) that uses the windows on a screen for its [principal](/agents/principal). A window there is an area in which a program shows something.

## App

A window belongs to an [app](/computer/app). The windows of all the apps lie in layers, one above the other.

## Overlap

If two windows overlap, the upper one hides a part of the lower one. The hidden part is still there, although nobody sees it.

## Overlay

An overlay is a layer that lies above other windows. It can dim them, so that they look darker. The windows themselves stay as they are.

## Focus

The window with the focus receives what is typed on the keyboard. If the focus changes while the principal is typing, the next letters go to another window.

## Movement

To move a window is more than to look at it. The agent needs control for this, which means that it can act and not only observe.

# Edge

The edge is where a window ends. Every window has one, whether it lies on a screen, in a row or in time.

## Position

The position of the edges settles the range, which is everything that the window covers.

## Move

If an edge moves, it can reveal something that was outside before. This happens, for example, when a window on the screen is made larger.

## Outside

What lies outside the edge is unseen. This does not mean that it is not there. So the agent does not take what the window shows for the whole.

# Access

Access is what lets an agent or an app see a window or act in it.

## Mac

On a Mac, the system has protections that limit what an app can reach. A [protection override](https://support.apple.com/en-gb/149699) lifts them for a specific app. This app can then bypass the protection of keystrokes, which are the keys that somebody presses, of hidden windows and of all apps. This is much more than access to a single window.

## Replacement

If an app is replaced, its access may carry over to the app that takes its place. This is possible but not certain. So the agent verifies which access the new app has.

# Approval

An approval is the principal's yes, in their own words and before the act. An [effect](/agents/effect) is a step that needs this yes. The use of windows can depend on such steps.

## Installation

If the agent installs an app that works with windows, this is an effect.

## Permission change

If the agent changes a permission, this is an effect as well. A protection override is a case of this.

## Login item

A login item is something that starts by itself when somebody logs in. If the agent sets one up, this is also an effect.

## Report

The agent reports whether a login item starts the app. It also reports how both can be removed, the app and the login item. The removal of one does not have to include the other.

## Merge

The merge of a text about windows accepts the text. It approves no installation, no change of a permission and no login item.

# Slice

```rust
signal.windows(wide).map(|part| part.iter().sum::<f64>() / wide as f64)
```

In Rust, a slice is a row of values that lie side by side. It can be looked at through [windows of a fixed width](https://doc.rust-lang.org/std/primitive.slice.html). This line moves such a window along the row `signal` and calculates the average of what lies inside each time.

## Signal

`signal` is the whole row. In the example, it consists of the five numbers 1, 2, 3, 4 and 5.

## Width

`wide` says how many numbers the window holds, here 3. In the line, `part` is the window at one position. `sum` adds up its numbers, and the sum is divided by the width. `f64` is a kind of number that can have decimal places, and `wide as f64` turns the width into one.

## Stride

The stride is how far the window moves each time, here one place. So neighbouring windows overlap and have two numbers in common.

## Averages

The first window holds 1, 2 and 3, and its average is 2. The second average is 3, and the third is 4. Then the window has reached the end of the row. Five numbers and a width of 3 therefore give three averages.

## Iterator

An iterator is a part of a Rust program that hands out one item after another. The line gives back an iterator, and each item is an average. A [statement](/language/statement) gives a word a number or a yes or no, and this line does neither. It is an example of a program.

## Borrow

The window only borrows the numbers, which means that it looks at them where they lie. No copy of them is made.

## Zero width

A window with a width of zero would hold nothing. Rust answers this with a panic: the program stops with an error.

# Context

A context window is [how much text a language model can take into account](https://en.wikipedia.org/wiki/Context_window) at once. A language model is a program that has learned from many texts how words are used.

## Model

The window holds what the model can use for one answer. What lies outside has no part in this answer.

## Agent

An agent that works with a language model has such a window, too. If something that it needs is missing there, the agent looks it up and does not guess.

## Unseen

If the agent has not seen a part of something, it reports this. Otherwise the principal could think that the answer is about the whole.

# Game

In a [game](/game), a window is a limited time in which an action is possible or has an effect.

## Dodge

A dodge avoids the whole blow. A window for it is an opportunity: during this time, the [hero](/game/hero) can dodge a blow of the [enemy](/game/enemy).

## Expiry

The expiry is the end of the window. Whoever acts after it is too late, and the opportunity is gone.
