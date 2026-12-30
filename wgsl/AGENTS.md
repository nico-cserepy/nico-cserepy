↑ [part](/part)  
↑ [group](/group)  
↑ [language](/language)  
**WGSL**

[WGSL](https://www.w3.org/TR/WGSL/) is a [language](/language) in which a shader tells a graphics processor what to do.

1. A [shader](/shader) is a [program](https://www.w3.org/TR/WGSL/#shader-stages-sec) that runs at the vertex, fragment or compute stage.
2. A compute [invocation](/invocation) can use its position in the grid as the [name](https://www.w3.org/TR/WGSL/#builtin-inputs-outputs) of the input it checks.
3. The shader's [text](https://www.w3.org/TR/WGSL/#compute-shader-workgroups) sets the size of a [group](/group) of invocations with `workgroup_size`.
4. The [device](https://www.w3.org/TR/WGSL/#limits) sets a [limit](/limit) on the number of bytes a workgroup can share.
5. The resource [interface](https://www.w3.org/TR/WGSL/#resource-interface-of-a-shader) of an [entry](/entry) point includes resources it uses directly or through functions it calls.
6. A group number and a [binding](/binding) number together form a [reference](https://www.w3.org/TR/WGSL/#resource-interface) to one resource.
7. Each compute invocation has private [memory](/memory) and can share a [resource](https://www.w3.org/TR/WGSL/#address-space) with its workgroup.
8. A shared count of type `atomic<u32>` holds an unsigned whole [number](/number) in a [row](https://www.w3.org/TR/WGSL/#integer-types) of 32 bits.
9. The [scope](/scope) of a name determines which [part](https://www.w3.org/TR/WGSL/#declaration-and-scope) of a shader can use it.
10. The [code](https://www.w3.org/TR/WGSL/#function-restriction) of a function may [never](/never) call that function, even indirectly.
11. A [bracket](/bracket) and its mate group operations when no [rule](https://www.w3.org/TR/WGSL/#operator-precedence-associativity) says which comes first.
12. A [statement](/statement) that adds a signed integer to an unsigned [value](https://www.w3.org/TR/WGSL/#:~:text=WGSL%20has%20very%20limited%20implicit%20conversions) must first make their types agree.
13. Each invocation can add to a shared count in one [atomic](/atomic) [step](https://www.w3.org/TR/WGSL/#atomic-builtin-functions) without losing another invocation's update.
14. A workgroup [barrier](/barrier) marks the [place](https://www.w3.org/TR/WGSL/#sync-builtin-functions) where invocations wait for each other before reading a shared count.
15. Every invocation in a workgroup must join the [act](https://www.w3.org/TR/WGSL/#uniformity) of waiting at a barrier to preserve the [invariant](/invariant) of uniform control flow.
