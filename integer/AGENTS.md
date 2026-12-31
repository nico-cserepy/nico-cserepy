↑ [group](/group)  
↑ [part](/part)  
↑ [sign](/sign)  
↑ [word](/word)  
↑ [number](/number)  
**integer**  
↓ Latin tangere

An integer is a [number](/number) without a fraction, such as 7, 0 or -3.

1. [latin](/latin): Tangere meant to touch, and an integer was untouched, so nothing of it was missing.
2. Each further [bit](/bit) that a program keeps for it about doubles its [limit](/limit).

Where others use the word:

1. [github.com/WebAssembly/component-model/blob/main/design/mvp/Explainer.md](https://github.com/WebAssembly/component-model/blob/main/design/mvp/Explainer.md) says “integers: s8, u8, s16, u16, s32, u32, s64, u64”. An interface between two components names eight kinds, and the letter in front says whether each is signed. Inside a component only two kinds remain, one of 32 and one of 64 bits.
2. [www.w3.org/TR/WGSL/](https://www.w3.org/TR/WGSL/) says “WGSL does not have a concrete 64-bit integer type.”. An integer of WebAssembly can have 64 bits, and here it needs two numbers of 32. The word concrete matters, because the language counts with 64 bits before a shader runs.
3. [www.w3.org/TR/wasm-core-2/](https://www.w3.org/TR/wasm-core-2/) says “integers are interpreted by respective operations as either unsigned or signed in two’s complement representation”. An integer is only a row of bits here until a step reads it. The two kinds have 32 and 64 bits, and the larger one has no equal in WGSL.

Where others use it together with another word: [signed/integer](/signed/integer)
