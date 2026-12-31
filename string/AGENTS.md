↑ [part](/part)  
↑ [group](/group)  
↑ [row](/row)  
**string**  
↓ English streng

A string is a finite [row](/row) of symbols.

1. [english](/english): Streng meant a cord or a thread, and later a string was also a row of objects on one.
2. With a limited [number](/number) of symbols, all strings can be sorted by length, so each one has its own [place](/place) and can be counted.
3. Every possible [text](/text) is already among them, so a [reader](/reader) learns nothing from the mere fact that it is possible.
4. There are fewer short strings than long ones, so no [rule](/rule) can give every string a shorter [name](/name) of its own.
5. A program can keep a string in [memory](/memory) and pass on only its [address](/address) and its length.

Where others use the word:

1. [github.com/WebAssembly/component-model/blob/main/design/mvp/CanonicalABI.md](https://github.com/WebAssembly/component-model/blob/main/design/mvp/CanonicalABI.md) says “Strings are loaded from two pointer-sized values: a pointer (offset in linear memory) and a number of code units.”. A pointer is the address of the first symbol, and the code units give the length. So a string has no type of its own inside a component, and two integers lead to it.
2. [www.w3.org/TR/wasm-core-2/](https://www.w3.org/TR/wasm-core-2/) says “immutable sequences of values occur to represent more complex data, such as text strings or other vectors”. The core of WebAssembly mentions strings only as rows of values. That is our definition with values in place of symbols.

Where others use it together with another word: [refinement/string](/refinement/string), [string/type](/string/type)
