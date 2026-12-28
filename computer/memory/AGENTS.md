Memory is the place where a computer keeps the values that a running program works with.

# Dictionary

In the dictionary, memory can be the part of a computer that [stores data](https://en.wiktionary.org/wiki/memory). This is the sense chosen here. It can also be the [ability to recall something](https://dictionary.cambridge.org/dictionary/english/memory), or the thing that somebody recalls. These two senses are not meant.

The word with the nearest sense is [*record*](https://en.wiktionary.org/wiki/record). A record says what has happened, while memory holds what is the case now.

# Etymology

*Memory* goes back to the Latin [*memor*](https://en.wiktionary.org/wiki/memory), which means *mindful*.

# Usage

Other people use the word as well, for computers and for the mind.

## Mind

In philosophy, memory belongs to the mind. One question there is whether remembering is a [reconstruction](https://plato.stanford.edu/entries/memory), in which the mind builds the past anew. This is another sense, because a computer reads the value that is stored.

## Linux

Linux is an operating system, the program that manages a computer. It divides memory into pages and can [mark the pages](https://docs.kernel.org/admin-guide/mm/soft-dirty.html) that a program has written to. This is the sense chosen here.

## WebAssembly

WebAssembly is a format for small programs that run inside another program. Its standard describes a memory as a [sequence of bytes](https://webassembly.github.io/spec/core/exec/runtime.html). This is the sense chosen here, too.

## CUDA

CUDA is a system for calculating on graphics cards. There the computer and the card can each have a memory of their own, and values are [copied from one to the other](https://docs.nvidia.com/cuda/cuda-programming-guide/02-basics/understanding-memory.html). This is also the sense chosen here.

# State

```rust
health - harm
```

The state is all the values that hold at one moment. The example is a [fight](/game/fight) in a [game](/game) between a [hero](/game/hero) and an [enemy](/game/enemy). The hero has 100 points of [health](/game/health), and a blow does 30 points of harm. This [statement](/language/statement) gives the health that remains, which is 70.

## Three blows

Three blows that do 10 points of harm each also leave 70. The state is then the same as after the single blow. So the 70 in memory does not show how many blows there were.

## Enemy

The enemy has a state, too. Part of it is the threat list, on which the hero stands. The enemy's choice of a target depends on this list. When the fight ends, the list is reset, and memory no longer shows who was on it.

# Record

A record keeps what has happened. In the example, this is the combat log, which lists the blows. It shows whether there was one blow or three, and the state does not.

## Agent

An [agent](/agents) that reports how something came about needs written evidence, such as the combat log. The present state is not enough, because different events can lead to it.

# Snapshot

A snapshot is a copy of the state at one moment.

## Step

A program works in steps, and a blow is one of them. The snapshot is taken at the end of a step, when all its changes are complete.

## Midpoint

In the middle of a step, the values can be mixed. The hero's health may already be new while the threat list is still old. A snapshot taken at this point shows a state that never held in the game.

## Interval

Between two snapshots lies an interval. If a value changes in this time and then changes back, both snapshots show the same value, and the change is missed.

## Log

A row of snapshots is therefore not a full history. For the history, a program needs a log, to which it adds a line for each change.

# Byte

A byte is a small unit of data, and memory is made of bytes. In WebAssembly they form a single row, and each has a number, its address.

## Compiler

A compiler translates the text of a program into a form that a machine can run. It settles at which address a value such as the health lies. The bytes themselves do not say what they mean.

## Guest

The guest is the program that runs inside another one. It can use only the addresses within the bounds of its own memory.

## Host

The host is the program in which the guest runs. It has access to the guest's memory, so it can read the state from outside.

# Page

Here a page is a block of memory that the operating system manages as one piece. It has nothing to do with a [page on the web](/web/page).

## Process

A process is a program that is running. It needs permission to use a page, and without it the process cannot reach the values there.

## Shared block

Two processes can share a block of memory. Then both have to know its layout, which says where each value lies. Otherwise one of them could take the harm for the health.

## Write

The system can notice that something was written to a page. This does not tell it which value was written, because many values can lie on the same page.

# Limit

Memory is limited, so a program cannot keep everything in it.

## Container

A container is a closed area in which a program runs apart from others. Its memory can have a [limit in bytes](https://github.com/opencontainers/runtime-spec/blob/main/config-linux.md).

## Overflow

An overflow happens when the program needs more than the limit allows. It can lead to the termination of the program, and then the state in its memory is lost.

## Next step

What the next step needs is kept in memory. In the example, this is the hero's present health, because the next blow is subtracted from it.

## Storage

What is needed only later can go into storage, where it lies in a file. The combat log is a typical case, because the next blow does not depend on it.

## Recomputation

Some values are cheap to compute again. The program can discard them and recompute them when they are needed.

# Graphics card

A graphics card can do many calculations at once. How it gets its values depends on where its memory is.

## Separate memory

If the card has a separate memory, the values have to be copied to it before the calculation. The results are copied back afterwards.

## Shared memory

The processor and the card can also share one memory. Metal, Apple's system for graphics cards, has a [shared mode](https://developer.apple.com/library/archive/documentation/3DDrawing/Conceptual/MTLBestPracticesGuide/ResourceOptions.html) for this. Both then use the same values, and no copy is needed.

## Completion

Shared memory does not mean that a result is ready at once. The processor has to wait for the [completion of the card's work](https://developer.apple.com/library/archive/documentation/Miscellaneous/Conceptual/MetalProgrammingGuide/Mem-Obj/Mem-Obj.html) before it reads the result.

## Observer

An observer is a program that only looks at the state. Its access is read-only, so it cannot change the calculation that it watches.
