webassembly/wgsl

[webassembly](/webassembly): WebAssembly is a [spec](/spec) for portable programs that can reach only what a host makes available through interfaces.  
[wgsl](/wgsl): WGSL is a [language](/language) in which a shader tells a graphics processor what to do.

Where others use both words:

1. [dl.acm.org/doi/10.1145/3759425.3763398](https://dl.acm.org/doi/10.1145/3759425.3763398) says “framing the translation from WebAssembly Text (WAT) to WGSL as a fine-tuning task for small language models”. The author sees a wide gap between the two languages: a stack on one side and a structured program on the other. So the paper lets a language model learn the translation from examples. Such a model can be wrong. A translation by fixed rules can be checked instead, and the types leave room for it.
2. [www.npmjs.com/package/@gasm-compiler/core](https://www.npmjs.com/package/@gasm-compiler/core) says “120+ WebAssembly instructions mapped to WGSL equivalents”. This program translates by fixed rules, and equivalents is its own word for what the two languages share. It keeps one memory as a row of numbers and rebuilds the jumps as loops. It refuses a program that calls functions from outside, so a component has to bring everything along that it needs.
