A kernel is the small inner part of a program that does the actual calculation, usually once for each piece of a large amount of equal work.

# Dictionary

In the dictionary, a kernel can be the [core of a program](https://en.wiktionary.org/wiki/kernel). On a graphics card, it is a [function that runs for a whole batch](https://docs.nvidia.com/cuda/cuda-programming-guide/02-basics/intro-to-cuda-cpp.html), which is a large amount of equal work. Both senses are chosen here, and most of this text is about the second.

The word can also stand for a [seed](https://dictionary.cambridge.org/dictionary/english/kernel) or for the [core of an operating system](https://en.wiktionary.org/wiki/kernel), the program that manages a computer. These two senses are not meant.

The word with the nearest sense is [*shader*](https://en.wiktionary.org/wiki/shader). A shader is a program for a graphics card, and it can also draw pictures.

# Etymology

*Kernel* goes back to the Old English [*cyrnel*](https://en.wiktionary.org/wiki/kernel), a word for a small grain.

# Usage

Other people use the word as well, and not all of them mean a calculation on a graphics card.

## CUDA

CUDA is Nvidia's system for calculating on graphics cards. There a kernel is a function that [many threads](https://docs.nvidia.com/cuda/cuda-programming-guide/02-basics/intro-to-cuda-cpp.html) run at the same time. A thread is one run of the function. This is the meaning here.

## WGSL

WGSL is a language in which shaders are written. It calls one run of a shader an [invocation](https://www.w3.org/TR/WGSL). The word is different, but the thing is the same as a thread in CUDA.

## Lean

Lean is a program for mathematics. Its kernel is the small core that [checks the proofs](https://lean-lang.org/doc/reference/latest/Elaboration-and-Compilation). This is the first sense chosen here, and “Proof” explains it.

## Operating system

The kernel of an operating system [manages the resources](https://en.wikipedia.org/wiki/Kernel_(operating_system)) of the computer, such as its memory. This is another meaning, because it lets other programs work and does not calculate their results.

# Row

```rust
value[i] & 1
```

The example is a row of whole numbers, and the question is whether each of them is even or odd. This [statement](/language/statement) answers it for one number. The kernel runs it once for every number in the row.

## Index

`i` is the index, which says at which place of the row a number stands. It is counted from zero, so `value[0]` is the first number.

## Last bit

A computer writes a number in bits, which are zeros and ones. The sign `&` with a 1 keeps only the last bit. The numbers here are unsigned, which means that none is below zero.

## Even and odd

The last bit of an even number is 0, and that of an odd number is 1. So the kernel gives 0 for 12 and 1 for 13.

# Batch

A batch is all the pieces of equal work that are handed over together. In the example, it is the whole row.

## Piece

A piece is the part of the work that one run of the kernel does. The pieces have to be independent, so none may need the result of another. Whether 13 is odd does not depend on its neighbour. So the pieces can be calculated in any order.

## Column

A piece can be larger than one number. If the sum of each column of a table is wanted, one piece is a whole column. The kernel adds up its numbers, and the other columns do not matter for this.

## Graphics card

A [graphics card](/computer/graphics-card) can work on many pieces at once, so a batch suits it.

# Queue

The host is the program that gives the graphics card its work. It puts the kernels in a queue, and the card works through them. Each system has its own way to tell a kernel which piece it has.

## CUDA

```rust
block * size + thread
```

In CUDA, the queue is called a stream. The threads are divided into blocks of equal size, and the line calculates the index from them. Blocks and threads are counted from zero. With a size of 64, thread 0 in block 1 has the index 64.

## Metal

Metal is Apple's system for graphics cards. The pieces form a grid, and the kernel is given its place in it. In the settings for precision, reordering has to be forbidden. Otherwise the card could add decimal numbers in another order, and the rounding would change the result.

## OpenCL

OpenCL is a system for the devices of many makers. A kernel there can [ask for its index](https://registry.khronos.org/OpenCL/specs/3.0-unified/html/OpenCL_C.html), and the count can start at an offset instead of zero. If the buffer, the memory for the numbers, is shifted by the same offset, the kernel has to subtract the offset from the index.

## Completion

The host does not get the results at once. It has to wait for the completion of the kernel before it reads them.

# Guard

```rust
i < length
```

The guard is a question that keeps the kernel inside the row. `length` is how many numbers the row has. If the answer is no, this run of the kernel does nothing.

## Groups

The card starts the runs in whole groups. With a group size of 64, a row of 65 numbers needs 2 groups, which makes 128 runs. The indices 0 to 64 have a number, and the other 63 have none.

## Before reading and writing

The guard stands before the kernel reads a number and before it writes a result. If it came later, the kernel would already have used a place that does not belong to the row.

## Test

A [test](/computer/test) can show whether the guard works. Before the start, a sentinel is written into the unused places behind the results. This is a number that the kernel never gives, here 7. Afterwards every sentinel has to be there still. A 0 or a 1 in its place shows that the kernel wrote too far.

# Shader

A shader often calculates the colour of a pixel, which is one dot of a picture. A compute shader calculates something else, here the value of a statement. So it is a kernel.

## Source

The statement is the only source of the shader. A [build](/computer/run/build) turns it into a function, a part of a program that gives back a value. The word `return` stands before this value.

## Comparison

The [processor](/computer/processor) calculates the same statement, and the two results are compared. They have to be equal in every bit.

## Disagreement

If the results differ, the result of the shader is rejected. Then somebody investigates where the difference comes from.

## Shared error

If the statement itself is wrong, the processor and the shader make the same error, and the comparison does not show it. An independent [reader](/language/reader) can find it by working out the answer without the statement.

## Correction

A mistake is corrected in the statement and not in the shader. Then the shader is generated again from the new statement.

## Trust

The [principal](/agents/principal) does not have to trust the shader blindly. The trust goes as far as the coverage of the tests, which means the cases that they have tried.

# WebGPU

[WebGPU](https://www.w3.org/TR/webgpu) is an interface through which a program can use the graphics card. Its kernels are written in WGSL.

## Backend

A backend is the system that does the work underneath. WebGPU can use Metal, Vulkan or Direct3D for this. So the same kernel can run on different computers.

## First choice

WebGPU is the first choice for a kernel. A native alternative is written directly for one system, such as CUDA or Metal. It is chosen only if a measurement has shown that it is faster.

## WGSL

In WGSL, a kernel gets its index as coordinates, which are numbers for the directions of a grid. For a row, the first one is enough. A function in WGSL gives back its value with the word `return`.

## Access

WebGPU keeps every access within the bounds of the memory that the kernel was given. The guard is still needed, because the memory can be longer than the row.

## Host

A component is a program that runs inside another one, the host. It reaches the graphics card only through the host. If the code is untrusted, its kernel might never end. So the host sets a timeout, a time after which it gives up the kernel.

## Drawing

The results of a kernel can stay in the [memory](/computer/memory) of the card. If they are to be drawn, the next shader uses them there, and they need not be copied to the processor and back.

# Grammar

A kernel can also check many texts by a [grammar](/language/grammar), the rules that say which texts belong to a language.

## Rule table

The rules stand in a table made of bytes, which are small units of data. The kernel reads this table just as it reads the texts. So the same kernel can work with another grammar if it is given another table.

## Piece

Here a piece is a complete text and not a single sign. Whether a sign is allowed can depend on the signs before it, so the parts of one text are not independent. Two different texts are.

## Signal

For each text, the kernel gives a signal. It can say that there is no match, so the text does not fit the rules. It can also report multiple matches, so the text can be read in more than one way.

The error location is the place where the text breaks the rules. The accepted count says how much has been accepted so far, and it shows how far the work is from completion.

# Proof

In a program for mathematics, the kernel is the core that checks each [proof](/mathematics/proof). Other parts may help to find the proof, but only the kernel decides whether it is accepted.

## Step

A proof consists of steps, and the kernel checks every one of them. In a replay, a finished proof goes through the kernel again, step by step.

## Assumption

An assumption is something that a proof uses without proving it. The kernel checks only what follows from it. If the assumption is false, the result can be false, too, although every step is right.

## Independent implementation

An independent implementation is a second kernel for the same rules that was written separately. If both accept a proof, a mistake in one of them is less likely to matter. But they can still share an error, and then both accept the same wrong proof.
