↑ [group](/group)  
↑ [part](/part)  
↑ [place](/place)  
**memory**

Memory is a [place](/place) where a computer keeps values it can find again by name or address.

1. The term comes from the Latin word memoria for remembrance and has named part of a computer since 1946.
2. Within the [scope](/scope) of a variable, a program can use its [name](/name) to reach the value it holds.
3. A [shader](/shader) can keep a private value that only one [invocation](/invocation) sees.
4. In WGSL the invocations of a [kernel](/kernel) in one [group](/group) can share memory that starts at zero.
5. A [buffer](/buffer) can keep what one [step](/step) writes until the next step reads it.
6. An [atomic](/atomic) change to one shared [number](/number) lets other invocations see either the old number or the new one.
7. If an [event](/event) changes several numbers, an invocation that reads the [state](/state) too soon can still see some old numbers and some new ones.
8. Even with shared memory, a [processor](/processor) must wait for the [work](/work) that writes a result to finish before reading it.

Where others use the word:

1. [www.w3.org/TR/WGSL/](https://www.w3.org/TR/WGSL/) says “Each invocation has its own independent memory space in the form of variables in the private and function address spaces.”. In WGSL a memory consists of variables, and each variable has a type. Its size is fixed before the shader runs. What all invocations share stands in buffers instead. A buffer that holds one long row of u32 can play the memory of WebAssembly, with four bytes in each number.
2. [www.w3.org/TR/wasm-core-2/](https://www.w3.org/TR/wasm-core-2/) says “A linear memory is a contiguous, mutable array of raw bytes.”. In WebAssembly a memory is one long row of bytes, and a program finds each byte by its number. The bytes have no kind of their own. This is narrower than our page, where a name can lead to a value too. The row can also grow while the program runs.
