↑ [group](/group)  
↑ [part](/part)  
↑ [place](/place)  
**buffer**

A buffer is a [place](/place) in memory where a limited number of bytes can wait until another program or device reads them.

1. Since 1835 the term has been a word for something that softens a blow and since 1858 for something that keeps forces apart.
2. In a WebGPU buffer the bytes occupy a continuous [part](/part) of [memory](/memory) with consecutive addresses.
3. The device sets a [limit](/limit) on the [number](/number) of bytes when it creates the buffer.
4. A WebGPU [rule](/rule) makes that limit an [invariant](/invariant) for as long as the buffer exists.
5. [step](/step): [Row](/row) whose length fits steps of four bytes if `bytes % 4 == 0`.
6. If one program changes the [value](/value) of a byte and another reads it, the [order](/order) can affect what the second program reads.
7. While the host has [permission](/permission) to read a mapped WebGPU buffer, the graphics [processor](/processor) cannot use that buffer until the host unmaps it.

[code](/code)  
```rust
bytes % 4 == 0
```
