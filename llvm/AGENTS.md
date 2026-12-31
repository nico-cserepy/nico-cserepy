↑ [part](/part)  
↑ [group](/group)  
**LLVM**

[LLVM](https://llvm.org) is a [group](/group) of parts from which people can build a compiler for many languages and processors.

1. Such a [compiler](/compiler) has a [part](https://aosabook.org/en/v1/llvm.html#:~:text=Three%20Major%20Components) that reads the text, one that improves it and one that writes for a processor.
2. The parts share a [language](/language) of their own, and each [instruction](https://aosabook.org/en/v1/llvm.html#:~:text=low-level%20RISC-like%20virtual%20instruction%20set) of it belongs to no real processor.
3. A text in this language can still fit only one kind of [processor](/processor), so the same program can need another [text](https://webassembly.org/docs/faq/#why-not-just-use-llvm-bitcode-as-a-binary-format) elsewhere.
4. The [result](/result) can also be a program in [WebAssembly](https://webassembly.org/docs/faq/), which is the same for every processor.

Where others use the word:

1. [webassembly.org/docs/faq/](https://webassembly.org/docs/faq/) says “LLVM IR is meant to make compiler optimizations easy to implement”. IR is the language in the middle. The makers of WebAssembly explain here why they did not take it. It may change and may differ between processors, while a shared language has to stay the same.
