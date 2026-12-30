↑ [group](/group)  
↑ [part](/part)  
↑ [place](/place)  
**entry**

An entry is a [place](/place) in a program where a run begins by calling a particular function.

1. The term has meant a door or the [act](/act) of going in since about 1300.
2. In a WebGPU [module](/module) a [shader](/shader) starts at an entry point marked `@vertex` or `@fragment` or `@compute`.
3. A [pipeline](/pipeline) can select an entry by [name](/name) even when the module contains several shaders.
4. A [traversal](/traversal) of the [graph](/graph) of functions from that entry finds every function it can call, directly or indirectly.
5. A [resource](/resource) needs a [binding](/binding) only if one of those functions or the entry itself uses it.
6. Before the run the [host](/host) can check [permission](/permission) for every resource the entry can reach.
