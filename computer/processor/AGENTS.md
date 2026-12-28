A processor is the central part of a computer, which carries out the instructions of its programs.

# Dictionary

In the dictionary, a processor can be the [central processing unit](https://en.wiktionary.org/wiki/processor) of a computer, or CPU for short. This is the sense chosen here. The word can also stand for a [kitchen appliance](https://en.wiktionary.org/wiki/processor), a [clerk](https://en.wiktionary.org/wiki/processor) or a [business](https://dictionary.cambridge.org/dictionary/english/processor) that processes something. These three senses are not meant.

## Nearest word

The word with the nearest sense is [*graphics card*](https://en.wiktionary.org/wiki/graphics_card). It is the part of a computer that produces the pictures on the screen. It can also calculate, and then it works on many numbers at once.

# Etymology

*Processor* is made up of [*process* and the suffix *-or*](https://en.wiktionary.org/wiki/processor). A suffix is an ending that makes a new word out of another. So a processor is somebody or something that processes.

# Usage

Other people use the word as well, and not all of them mean a part of a computer.

## Computer

In computing, the central processing unit is the part that [carries out the instructions](https://en.wikipedia.org/wiki/Central_processing_unit) of a program. This is the meaning here.

## Python

Python is a programming language. Its module `multiprocessing` lets a program use [several processors](https://docs.python.org/3/library/multiprocessing.html) of one computer. The word has the same meaning there.

## Kitchen

A [food processor](https://en.wikipedia.org/wiki/Food_processor) is an appliance that cuts food. This is another meaning, because it processes food and not instructions.

## Writing

A [word processor](https://en.wikipedia.org/wiki/Word_processor) is used to write and edit a text. This is another meaning, too. Today it is usually a program, and the processor carries out its instructions.

# Work

```rust
operators * places * steps
```

The work says how much there is to calculate. `places` is how many entries the table of results has, and such a table is called a [tensor](/mathematics/tensor). `steps` is how often the calculation is repeated.

## Operators

An operator is a sign that calculates something, such as `+` or `*`. `operators` is a weighted count, which means that not every operator counts the same. A power, which multiplies a number by itself several times, has a weight of 20.0. So it counts as much as twenty ordinary operators.

# Choice

```rust
outside > 0.0 || work < 1000000.0 || work < 100.0 * chain || work < 10.0 * moved
```

Some calculations can be done by the processor or by the graphics card. This [statement](/language/statement) chooses between them. If it is true, the processor does the work, and otherwise the graphics card does it. The sign `||` means “or”, so one true part of the four is enough for the processor.

## Outside

`outside` says whether the calculation touches something other than numbers, such as a file. If it does, the value is 1.0, and the processor does the work. If there are only numbers, the value is 0.0, and the other three parts decide.

## Small work

The second part is true if the work is less than 1000000. So small work always stays on the processor.

## Longest dependency

A dependency exists where one operator needs the result of another and has to wait for it. `chain` is the number of operators in the longest dependency. The processor does the work if it is less than 100 times this number.

## Moved numbers

`moved` is how many numbers are moved between the processor and the graphics card. The processor does the work if it is less than 10 times this number.

# Batch

A batch is a lot of equal work in which the parts do not wait for each other. The example is a formula with 10 operators that is calculated once for each of 100000 places. So the work is 10 * 100000 * 1, which is 1000000.

## Limits

There are only numbers, so `outside` is 0.0. The work is not less than 1000000, because it is exactly as much. The chain has 10 operators, so its limit is only 1000. 100000 numbers are moved, and ten times as many are 1000000, which again is equal to the work.

## Equality

The sign `<` means “less than”, so it is false when both sides are equal. In the batch, all four parts are false, and the graphics card does the work.

# Transfer

A transfer is the moving of numbers between the processor and the graphics card. In the same batch, let there be one more number to move, so 100001. Ten times as many are 1000010, and the work of 1000000 is less than that. Now the last part is true, and the processor does the work.

# Chain

A chain is a calculation in which each step needs the result of the step before. The example has 10 operators, 50 places and 2000 steps. 10 * 50 * 2000 is 1000000, so it is the same work as in the batch.

## Length

The steps have to wait for each other, so the longest dependency goes through all of them. It has 10 * 2000 operators, which is 20000. A hundred times as many are 2000000, and the work is less than that. So the processor does it, although the batch with the same work goes to the graphics card.

# Core

A core is the part of a CPU that carries out the instructions. It suits work in which the next step depends on the previous answer.

## Fight

In a [fight](/game/fight), the hero chooses the next [spell](/game/spell) by what the previous one has done to the enemy. So the spells of one fight cannot all be calculated at once.

## File

The reading of a file is work for a core, too. An answer has to be there before the step that needs it can begin.

# Measurement

The limits under “Choice” come from a benchmark, which is a test that measures how fast a computer does a certain work. The measured numbers were rounded, so the limits are estimates. Close to a limit, the other choice could be just as good.

## One machine

The benchmark was made on one machine only. There the processor and the graphics card share one memory.

## Separate memory

In other machines, the graphics card has a memory of its own. The limits have not been tested there, so nobody knows yet whether they fit.
