A run is a single calculation that answers one question, and whoever repeats it gets the same answer.

# Etymology

*Run* goes back to the Old English [*rinnan*](https://en.wiktionary.org/wiki/run), which stood for a motion.

# Dictionary

In the dictionary, a run can still be a [movement](https://dictionary.cambridge.org/dictionary/english/run) on foot. This sense is not meant. A run can also be the [execution](https://en.wiktionary.org/wiki/run) of a program, which means that a computer carries the program out. This is the sense chosen here.

## Nearest word

The nearest word is *build*. A [build](/computer/run/build) makes a program, and a run carries it out.

## Meaning here

The first sentence of this text asks for more than an execution. A run answers one question, and a repetition has to give the same answer.

# Usage

Other people use the word for an execution, too, and three commands show what they execute.

## Cargo

Cargo is a tool for projects in the programming language Rust. Its command `cargo run` [starts the program](https://doc.rust-lang.org/cargo/commands/cargo-run.html) of a project.

## Docker

Docker does not start a program alone. A container is a running copy of a program that is packed together with what it needs, and `docker container run` [starts a new one](https://docs.docker.com/reference/cli/docker/container/run).

## Python

In [Python](/computer/python), a program can start another one. The function `subprocess.run` [carries out a command](https://docs.python.org/3/library/subprocess.html) and waits until it is finished.

All three mean an execution. The meaning here adds the one question and the same answer.

# Leveling

The example is a question about [leveling](/game/leveling) in a [game](/game). A [hero](/game/hero) needs only two more opponents for the next level. How many seconds do these last [fights](/game/fight) take?

## Start

The time starts with the first [cast](/game/cast), which is the use of a [spell](/game/spell).

## Finish

The time ends with the second defeat, because it brings the next level. After it, neither a rest nor a walk counts any more. Both are needed only once, between the two fights.

# Tensor

The times stand in a [tensor](/mathematics/tensor), a table of numbers with any number of sides. Here it has one side, the activity, and each activity leads to one entry. A second tensor of the same kind says how often each activity occurs:

| activity | seconds | count |
|---|---|---|
| fight | 3.0 | 2.0 |
| rest | 18.0 | 1.0 |
| walk | 5.0 | 1.0 |

## Rest and walk

In the [rest](/game/rest), the hero recovers from the first fight. The walk leads to the second opponent.

# Sum

```rust
sum(activity, seconds * count)
```

The sum goes through the side `activity`. For each activity, it multiplies the seconds by the count, and it adds up the results.

## Alphabetical order

The activities are added in alphabetical order. The fights take 6.0 seconds, and with the rest it is 24.0. With the walk, the total is 29.0 seconds.

## Rounding

The order matters because a computer keeps only a [limited number of digits](https://en.wikipedia.org/wiki/Floating-point_arithmetic) and has to round. In another order, the last digit of a sum can be different.

## Alternative

The sum does not show what happens first and what happens later. A fold can do this, and here it gives the same total.

# Fold

```rust
[fight, rest, walk, fight].iter().copied().fold(0.0_f64, |elapsed, seconds| elapsed + seconds)
```

A [fold](https://en.wikipedia.org/wiki/Fold_(higher-order_function)) goes through a list and carries one value along from step to step. Here the list holds the seconds of each activity, and the fight stands in it twice.

## Elapsed

`elapsed` is the value that is carried along. It says how many seconds have passed so far, and it begins with zero.

## Step

The expression `elapsed + seconds` is calculated at each step, and it uses the previous value. The steps follow the order of time, so `elapsed` becomes 3.0, 21.0, 26.0 and finally 29.0.

The total is the same as that of the sum, because these numbers need no rounding. With other numbers, the two could differ in the last digit.

# Question

The question of a run therefore has to settle more than what somebody wants to know. It settles how the answer is calculated, too.

## Word

The word is the [name](/language/name) of what is asked for. In the example, it stands for the seconds until the second defeat.

## Statement

The [statement](/language/statement) is the line of Rust that calculates this value. In the example, it can be the sum or the fold, and the question says which.

## Rounding

The numbers have the format binary64, which stores each of them in 64 bits. A bit is a 0 or a 1. In Rust, this format is called `f64`.

A result that does not fit is rounded to the nearest number of this format. If it lies exactly in the middle between two, there is a tie. Then the even one is taken, which is the one whose last bit is 0.

A multiplication and an addition are separate steps. In the sum, `seconds * count` is rounded first, and the addition is rounded after it.

## Repetition

With all this settled, a repetition gives the same answer if its input is identical.

## Input

An [input](/computer/input) is data that comes from outside. In the example, it is the seconds and the counts. The question identifies it by its [hash](/git/hash), a number that a fixed rule calculates from the bytes. The same bytes and the same rule give the same hash.

In a collision, two different inputs have the same hash. This is possible, but very rare.

# File

The input of the example is small enough for this text. A large table, for instance one with the times of a whole leveling, lies in a file.

## Address

The address says where the file is, and the hash says which content it must have.

## Wrong hash

If the file has a wrong hash, it is refused.

# Answer

With the right input, the run gives its answer, and this is a tensor again. In the example it has no side, so it is a single number: 29.0 seconds.

## Hash

An answer can be a large table, too. Then two people compare the hashes of their answers. If these differ, the answers differ. If they are the same, the answers are almost certainly the same, and only a collision could deceive the two.

# Machine

The two people may have different machines, but the question does not change with the machine.

## Processor

The [processor](/computer/processor) is the part of a computer that carries out the instructions of its programs. It can calculate the sum and the fold step by step.

## Graphics card

A [graphics card](/computer/graphics-card) can calculate many entries in parallel, which means at the same time. In the sum, no product has to wait for another. In the fold, each step needs the previous one.

## Same bits

Whichever machine calculates, the result must have the same bits.

## Comparison

To check this, both machines get the identical question, and their answers are compared down to the last digit. If there is a mismatch, the answer is refused.

## Design

So far, this is only a design. The calculator for it is planned, no comparison has been measured, and there has been no [test](/computer/test) on a device.
