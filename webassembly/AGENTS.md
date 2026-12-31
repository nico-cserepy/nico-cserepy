↑ [part](/part)  
↑ [group](/group)  
↑ [row](/row)  
↑ [text](/text)  
↑ [spec](/spec)  
**WebAssembly**

[WebAssembly](https://webassembly.org) is a [spec](/spec) for portable programs that can reach only what a host makes available through interfaces.

1. A [number](/number) in it is an integer or a [float](https://www.w3.org/TR/wasm-core-2/#syntax-float), and either has 32 or 64 bits.
2. A [sandbox](/sandbox) gives a program a [place](https://webassembly.org#:~:text=sandboxed%20execution%20environment) to run with restricted access to memory.
3. A [component](/component) is a [part](https://component-model.bytecodealliance.org/design/why-component-model.html#components) that interacts with other components only through imported and exported functions.
4. An [interface](/interface) gives one name to a [group](https://component-model.bytecodealliance.org/design/interfaces.html#interfaces) of functions and types.
5. An interface can offer a [string](/string), and inside the component it becomes one [integer](https://github.com/WebAssembly/component-model/blob/main/design/mvp/CanonicalABI.md#flattening) for its address and one for its length.
6. A [world](/world) lists by [name](https://component-model.bytecodealliance.org/design/worlds.html#wit-worlds) the capabilities a component requires and those it offers.
7. It is an [abstraction](/abstraction) of a processor, so compilers can translate many a [language](https://webassembly.org/getting-started/developers-guide/) into it.
8. Values can come in with a call, but each [act](https://component-model.bytecodealliance.org/design/worlds.html#:~:text=The%20only%20ways%20a%20component%20can%20interact) outside needs a [capability](/capability) that the host has granted.
9. As in a [nerve](https://component-model.bytecodealliance.org/design/worlds.html#:~:text=The%20only%20ways%20a%20component%20can%20interact), a [message](/message) comes in by one way and goes out by another, because exports and imports stay apart.

Where others use the word:

1. [webassembly.org/getting-started/developers-guide/](https://webassembly.org/getting-started/developers-guide/) says “Compile a WebAssembly module from…”. Below this line stands a list of more than twenty languages. A module is one finished program. So the word names a place here to which many languages lead, and this is why it is an abstraction of all of them.

Where others use it together with another word: [webassembly/wgsl](/webassembly/wgsl)
