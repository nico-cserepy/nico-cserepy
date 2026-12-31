↑ [group](/group)  
↑ [part](/part)  
↑ [sign](/sign)  
↑ [symbol](/symbol)  
↑ [bit](/bit)  
**boolean**

A boolean is a [bit](/bit) that stands for yes or no.

1. Each [predicate](/predicate) gives a boolean as its [result](/result).
2. term: The word keeps the name of the mathematician George Boole, after whom an algebra was called Boolian in 1851.

Where others use the word:

1. [www.w3.org/TR/WGSL/](https://www.w3.org/TR/WGSL/) says “WGSL has types describing booleans and numbers (integers and floating point).”. Here a boolean has a type of its own. It is no number, so a shader has to turn it into one before it can write it into a buffer.
2. [www.w3.org/TR/wasm-core-2/](https://www.w3.org/TR/wasm-core-2/) says “32-bit integers also serve as Booleans and as memory addresses.”. WebAssembly has no type for it. A comparison gives the integer 1 for yes and 0 for no, so a boolean has 32 bits there and only one of them says something.
