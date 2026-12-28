A statement is a line in the programming language Rust that gives a word its value.

# Etymology

*Statement* is made up of the verb [*state* and the suffix *-ment*](https://en.wiktionary.org/wiki/statement). A suffix is an ending that makes a new word out of another. So a statement is something that is stated, but the form of the word does not say what.

# Dictionary

In the dictionary, a statement can be a [declaration](https://en.wiktionary.org/wiki/statement), with which somebody says something, or an [instruction](https://en.wiktionary.org/wiki/statement) in a computer program. It can also be a [record of an account](https://dictionary.cambridge.org/dictionary/english/statement), such as one from a bank. These three senses are not meant.

Here a statement is a line of Rust, and it says what a word is worth. Rust itself has another word for such a line, *expression*.

# Usage

## Law

In the American rules of evidence, a statement is something that a person says, writes or does in order to [assert something](https://www.law.cornell.edu/rules/fre/rule_801). This is another meaning, because it is about a person and not about a line that can be calculated.

## JavaScript

JavaScript is a programming language. One of its statements is the [block](https://developer.mozilla.org/en-US/docs/Web/JavaScript/Reference/Statements), which holds several other statements together. This is another meaning, too, because a block does not have to give a word its value.

## Rust

In Rust, a statement is a step inside a block, and a part that gives a value is called an [expression](https://doc.rust-lang.org/reference/statements-and-expressions.html). So what is called a statement here is an expression there.

# Kick

The example is a [fight](/game/fight) in a [game](/game). An [enemy](/game/enemy) is casting a [spell](/game/spell), and the [hero](/game/hero) stops it with a kick. A kick is an [interrupt](/game/interrupt). The question is how much time the enemy loses.

## Word and value

The answer gets a word, *lost time*, and a line of Rust gives this word its value.

## Scalar

The value is a scalar, which means a single value. It can be a number, like the seconds in the example, or a yes or no.

## Table

Many values together form a table, which is called a [tensor](/mathematics/tensor). For one kick, a scalar is enough.

## Steady caster

The enemy is a steady caster, who uses no other spell and starts again as soon as possible. So every second until the next [cast](/game/cast) is lost. To count these seconds, one has to know where the count begins.

# Start

```rust
0.0
```

The start is the second at which the cast begins. The clock belongs to this cast, so it shows 0.0 at that moment. A number alone is a statement, too, because it gives the word *start* its value.

# Progress

The progress is how many seconds have passed from the start of the cast to the impact of the kick.

## Input

No line here calculates the progress. It is an input, which is a value that comes from outside. The impact ends the progress, but the enemy cannot start again yet.

# Lockout

The lockout is the time after the impact in which the enemy cannot cast any spell of the same school. A school is a group of spells, such as fire. The lockout is an input as well, and it is also given in seconds.

The next cast of this school can begin when the lockout is over. So the lockout follows directly on the progress, and the two can be added.

# Lost time

```rust
progress + lockout
```

The lost time is how many seconds pass from the start of the stopped cast to the start of the next one. The line gives this word its value.

## Changed input

If the kick lands later, the progress is a different number, but the line stays the same.

## Result

The result is calculated again from the new input, so nobody has to correct it by hand. The line covers a single kick.

# Functions

For several kicks, a plus between two words is not enough. A function is a part of a program that takes values and gives one back.

## Several kicks

A [run](/computer/run) is a computation that gives everybody the same answer. It has two functions for this. `sum` adds up the lost time of all the kicks. `fold` goes from one kick to the next, and each step starts from the previous total.

## Planned functions

Five more functions are planned for a calculator:

- `min` takes the smaller of two numbers.
- `max` takes the larger of two numbers.
- `clamp` keeps a number between two limits.
- `select` takes one of two values, and a yes or no decides which.
- `mix` blends two numbers, and a weight says how much the second one counts.

# Calculator

The calculator is a planned program that works out the value of a statement. For this, it treats the statement itself as a function.

## Name

The [name](/language/name) of the function is the path of the word.

## Argument

An argument is a value that the function gets from outside. The function for the lost time has two, the progress and the lockout.

## Call

A call is the use of a function. It gives each input together with its name, so the progress cannot be mistaken for the lockout.

## Constant

A function without an argument is a constant. The start is one, because its line needs nothing from outside.

## Refusal

Some lines have no value that could be calculated. The calculator refuses them and names the place and the reason:

- The [syntax](/language/syntax) is wrong, for example because a bracket is missing.
- A name is unknown.
- A value has the wrong kind, such as a yes or no instead of a number.
- The words form a circle, so each needs the other's value first.
- The block in the text differs from the line in the folder.

## Plan

The functions that give a number are left to a future build.

# Build

A [build](/computer/run/build) turns lines of Rust into a program that a computer can run. The current one works on the [check](/agents/check), a row of questions about a [proposal](/agents/proposal).

## Reading

The build takes the lines from the `rust` blocks in the text. Each block has to match the folder that is named like its heading. The answer to each line is a yes or no.

## One function

Each line becomes a condition, and all the conditions together become one function. The lost time is a number, so it has to wait for the future build. Then the same line can be calculated on more than one machine.

# Machine

The target is the machine that a program is made for. For a statement, it is the [processor](/computer/processor), the part of a computer that carries out the instructions of its programs.

## Future target

The [graphics card](/computer/graphics-card) is a future target. It can do the same step on many numbers at once.

## Requirement

Both machines have to give the same bits, which means that their results are equal down to the last digit. For this, they need the same number format and the same order of operations, and they have to round in the same way.

## Test

A [test](/computer/test) compares the two results. If the lost time differs in a single bit, the requirement is not met.
