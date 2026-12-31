signed/integer

[signed](/signed): Signed is a [number](/number) that keeps room for a minus, so it can be less than zero.  
[integer](/integer): An integer is a [number](/number) without a fraction, such as 7, 0 or -3.

Where others use both words:

1. [www.w3.org/TR/WGSL/](https://www.w3.org/TR/WGSL/) says “The type is the set of 32-bit signed integers.”. WGSL calls this type i32 and has another one, u32, without a sign. So the type decides, and a division reads its numbers as their type says. The bits and the way to write a minus are the same as in WebAssembly. A program can take the same bits as either type, so a translation loses no value.
2. [www.w3.org/TR/wasm-core-2/](https://www.w3.org/TR/wasm-core-2/) says “There is no distinction between signed and unsigned integer types.”. WebAssembly keeps only the bits. A step that needs to know, such as a division, exists twice and says itself how it takes them. So the reader decides here, and the integer has no sign of its own.
