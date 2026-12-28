A graphics card is the part of a computer that calculates the pictures for the screen and can do the same step on many numbers at once.

# Dictionary

In the dictionary, a graphics card is a [board for the display](https://en.wiktionary.org/wiki/graphics_card) of a computer, or one for its [video output](https://dictionary.cambridge.org/dictionary/english/graphics-card). Both entries describe the same thing, and this is the sense chosen here.

Two words have a near sense. [*Video card*](https://en.wiktionary.org/wiki/graphics_card) is another name for the same board. A [*GPU*](https://en.wiktionary.org/wiki/GPU) is only the chip that does the calculation.

# Etymology

The word is put together from [*graphics* and *card*](https://en.wiktionary.org/wiki/graphics_card). *Graphics* are pictures, and *card* means a board here.

# Usage

Other people use graphics cards for pictures and for other calculations. Some of them speak of the GPU and not of the card.

## WebGPU

WebGPU is an interface for websites. With it, a website can [use the GPU from the browser](https://developer.mozilla.org/en-US/docs/Web/API/WebGPU_API), the program that shows the page. The name speaks of the chip, so it does not matter whether the chip sits on a board of its own.

## Computing

Wikipedia describes how GPUs are also used for [calculations that can run in parallel](https://en.wikipedia.org/wiki/Graphics_processing_unit), which means at the same time. The result need not be a picture.

## Blender

Blender is a program for three-dimensional pictures. It can use the [graphics card for rendering](https://docs.blender.org/manual/en/latest/render/cycles/gpu_rendering.html), which means calculating the finished picture from a described scene.

# Board

A [graphics card](https://en.wikipedia.org/wiki/Graphics_card) is a board with a chip on it, the GPU. The chip does the calculation, and the board connects it to the rest of the computer.

## Display

A display shows a picture as many small dots, the pixels. Each pixel has a number for its brightness. The example is a picture that is made brighter: the card calculates a new number for every pixel.

## Integrated GPU

An integrated GPU has no board of its own. It shares the memory of the computer with the processor, the chip that runs the ordinary programs. In a broad sense, it is called a graphics card, too.

# Lane

A lane is one of the many places on a graphics card where a calculation runs. Every lane does the same step, but each does it on an entry of its own. In the example, an entry is the number of one pixel, and the step makes it larger.

## Independent entry

An entry is independent if it does not need the result of another entry. The new number of a pixel depends only on its old one, so all pixels can be calculated at once. The same is true for many tables of numbers, which are called [tensors](/mathematics/tensor).

## Chain

In a chain, each step needs the result of the step before. The second step has to wait for the first, so more lanes do not make a single chain faster.

## Kernel

A kernel is the small program that every lane runs. It is written for one entry, and the card runs it for a whole batch, which is a large number of entries handed over together. In the example, the kernel makes one pixel brighter, and the batch is the picture.

## Fight

A simulation calculates a [fight](/game/fight) in a game without anybody playing it. Within one fight, each moment follows from the one before, so the fight is a chain. But many fights are independent of each other, and each can have its own lane.

# Groups

```rust
(entries / width).ceil()
```

A graphics card starts its lanes in groups and not one by one. This line says how many groups are needed. `entries` is the number of entries, and `width` is the number of lanes in one group. `ceil` rounds up to the next whole number, because there is no half group.

## Width

Here the width is 64. If a row of the picture has 65 pixels, there are 65 entries, one more than a group can take. 65 divided by 64 is a little more than 1, so the result is 2 groups.

## Workgroup

WGSL is a language in which programs for graphics cards are written. It calls such a group a [workgroup](https://www.w3.org/TR/WGSL).

## Length

The length is how many entries the table really has, here 65. The kernel needs it for the guard, which is explained under “Spare”.

# Spare

```rust
groups * width - entries
```

A spare lane is one that has no entry. The line says how many there are. Two groups of 64 are 128 lanes, and 65 of them have a pixel. So 63 lanes are spare.

## Guard

The guard is a question at the beginning of the kernel: is the number of this lane smaller than the length? The lanes are counted from 0, so lanes 0 to 64 get a yes. All the others get a no and do not access the table. Without the guard, they would reach for entries that do not exist.

# Host

The host is the program on the processor that gives the graphics card its work. The kernel only calculates, and the host does everything around it.

## File and network

A kernel cannot open a file or use the network. The host fetches the data, for example the picture, and gives it to the card. It also saves the result.

## Shader

A shader is a program for a graphics card, and a kernel is one kind of it. A [build](/computer/run/build) turns written lines into a program that a machine can run. For a graphics card, this program is a shader, and the host hands it to the card.

## Queue

The host puts its jobs in a queue, and the card works through them. Meanwhile the host can do something else. When it needs a result, it has to wait until the job is finished.

# Transfer

A transfer brings the data to the graphics card and the result back. It takes time, although nothing is calculated.

## Separate memory

A card with a board of its own usually has a separate memory. The picture has to be copied there before the kernel can start. If the processor needs the result, this is copied back.

## Shared memory

With shared memory, the processor and the GPU use the same memory, so this copy is not necessary. But the processor still has to wait for the completion of the job. Before that, some entries could still be old.

## Resident data

Resident data is already in the memory of the card and stays there. The next job can reuse it without a new copy. If the picture is first made brighter and then sharper, it has to be copied to the card only once.

## Processor

The graphics card does not start by itself. The processor launches each job, and the choice between the two machines is made there as well.

## Small job

A small job is better done by the processor. For a single row of 65 pixels, the transfer and the launch can take longer than the calculation itself. The card is worth it when there are very many entries.

# Answer

A [run](/computer/run) is a computation that gives everybody the same answer. So the graphics card has to give the same bits as the processor, which means that the results are equal down to the last digit.

## Rounding

A computer keeps only a limited number of digits, so it rounds. If many numbers are added in a different order, the rounding is different, and the last digit can change. Therefore both machines have to keep the same order and round at the same places.

## Fast math

Fast math is a setting that lets a machine change the order or leave out a rounding to save time. For a picture, nobody may notice the difference. In a run it is an error, because the bits are no longer the same.

## Comparison

The processor calculates the same thing, and the two answers are compared. If there is a disagreement, even in one bit, the answer of the graphics card is rejected.
