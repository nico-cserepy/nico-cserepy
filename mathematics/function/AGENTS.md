A function is a rule that gives exactly one answer to each input it accepts, and the same input always gets the same answer.

# Etymology

*Function* goes back to a Latin word that means [*performance*](https://en.wiktionary.org/wiki/function#Etymology). So the word speaks of something that is carried out, but it does not say what.

# Dictionary

In the dictionary, a function can be a [purpose](https://dictionary.cambridge.org/dictionary/english/function), which is what a thing is there for. This sense is not meant. A function can also be a relation in which [each input has exactly one value](https://en.wiktionary.org/wiki/function#Noun). This is the sense chosen here, and the value is called the answer.

Two words have a near sense. A [*procedure*](https://en.wiktionary.org/wiki/procedure#Noun) is a method, so it says how something is done. A [*map*](https://en.wiktionary.org/wiki/map#Noun) is a relation that leads from one thing to another.

# Usage

Other people use the word as well, and not all of them ask for the same strictness.

## Mathematics

In mathematics, a function is a [relation](https://en.wikipedia.org/wiki/Function_(mathematics)) between two sets, which are collections of things. It gives each thing in the first set exactly one thing in the second. This is the meaning here.

## Programming

In programming, a function is a part of a program. It is called [pure](https://en.wikipedia.org/wiki/Pure_function) if the same input always gets the same answer and nothing else is changed on the way. Only a pure function has the meaning chosen here.

## Rust

Rust is a programming language. A function there has a name, and a program uses it by a [call](https://doc.rust-lang.org/reference/items/functions.html). Not every such function is pure, so this sense is wider than the one here.

# Question

A function is like a question that is always asked in the same way. Only the input is different from one time to the next.

## Input

The input is what the function is asked about. All the inputs that it accepts form its domain.

## Answer

For each input in the domain, the answer is a single value. If two values were possible, the rule would not be a function.

## Repetition

Whoever asks again with the same input gets the same answer. The repetition changes nothing.

## Purity

This works because the function is pure. Its answer depends on the input alone, and it does nothing except answer.

## Replay

A replay uses this. It calculates a [fight](/game/fight) in a [game](/game) once more, and with the same input the fight has to end in the same way.

# Map

A function can be written down as a map. This is a list of [names](/language/name) in which each name has its answer beside it.

```rust
names.windows(2).all(|pair| pair[0] < pair[1])
```

The line asks whether the names are in order and whether each of them occurs only once. `names` are the inputs of the map.

## Table

The map is a table, and nothing has to be calculated for an answer. One looks up the name and reads what stands beside it.

## Sorted names

[`windows(2)`](https://doc.rust-lang.org/std/primitive.slice.html#method.windows) goes through the list and shows two neighbors at a time. In each pair, the first name has to come before the second. A repeated name does not come before itself, so it makes the line false. If the line is true, no name can have two answers.

## Outside the domain

A name that is not in the table lies outside the domain. The map has no answer for it.

## Git

[Git](/git) is a program that records the versions of a folder. For each folder, it keeps a map. A name in the folder goes in, and a [hash](/git/hash) comes out, which is a number calculated from the content.

A map has to list every input. A rule can also be written as a line that calculates the answer.

# Statement

A [statement](/language/statement) is a line of Rust that gives a word its value. It can be used as a function: the inputs go into the line, and the value is the answer.

## Argument

An argument is an input that is handed to the function. It can be a number, such as the [health](/game/health) of a [hero](/game/hero). It can also be a boolean, which is a yes or no.

## Path

The path of the word says which function is meant in a call. It leads through the folders to the word.

## Rust

In Rust, the word becomes the name of the function. Such names are written in [snake case](https://doc.rust-lang.org/book/ch03-03-how-functions-work.html), with small letters and an underscore between the words. So `return-trip` would become `return_trip`.

The documentation, which explains the word, is a separate text. The function contains only the rule. Whether it is pure depends on where its values come from.

# Clock

A function that reads the clock can give one answer now and another one later, although its arguments are the same.

## Hidden input

The time is then a hidden input. The answer depends on it, but it does not stand among the arguments.

## Caller

The caller is whoever uses the function. If the caller reads the clock and hands over the time as an argument, the input is no longer hidden. The same arguments then get the same answer again.

## Account

An [account](/web/account) can be a hidden input, too. This is the case if the answer depends on who is signed in. The caller then hands over the account as well.

# Fight

In a fight, it is easy to overlook an input. The example is a hero who fights an [enemy](/game/enemy), and the question is how much health the hero has at the end.

## Health

This health depends on many inputs. The health at the beginning is one of them, but it is not enough for the answer.

## Dice

Chance plays a part as well, as if somebody threw dice. In a calculated fight, the throws can come from a seed, a number from which all of them are calculated. If the seed is an input, the same throws come again.

## Equipment

The equipment of the hero is an input, too. If it is missing, a replay may calculate a different fight. With all the inputs, the way to the answer is fixed.

# Return trip

The return trip goes from the answer back to the input. A function does not promise that this is possible.

## Fight

The health at the end does not show how much was lost in the fight. A hero who began with more health and lost more can end with the same number.

## Unique input

The return trip is possible if each answer belongs to a unique input. The function that leads back is called the inverse.

## Agent

An [agent](/agents) may have an answer without the input that led to it. If the input cannot be recovered, the agent does not guess. It reports that the input is missing.

# Graphics card

If all the inputs are there, one question does not have to wait for the answer to another. A [graphics card](/computer/graphics-card), which can do the same step on many numbers at once, makes use of this.

## Parallel questions

The card answers many questions in parallel, which means at the same time. Each of them has its own input.

## Processor

The [processor](/computer/processor) is the part of the computer that carries out the instructions of its programs. For the same input, it has to give the same bits as the graphics card, so that the answers are equal down to the last digit.

# Judgment

Two machines have to agree, but two people do not. The example is a letter and the question whether it is kind.

## Letter

Both people read the same letter, and still they can disagree about its kindness. So the same input has two answers, and the judgment is not a function of the letter.
