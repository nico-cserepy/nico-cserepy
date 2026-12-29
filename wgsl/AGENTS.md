[WGSL](https://www.w3.org/TR/WGSL/) is a [language](/language) in which a shader tells a graphics processor what to do.

1. To keep every match in the total, each invocation can add to the shared count in one [atomic](/atomic) [step](https://www.w3.org/TR/WGSL/#atomic-builtin-functions).
2. A [barrier](/barrier) then marks the [place](https://www.w3.org/TR/WGSL/#sync-builtin-functions) where the workgroup waits before reading the final count.
3. A group number selects a set of resources and a [binding](/binding) number completes the [reference](https://www.w3.org/TR/WGSL/#resource-interface) by selecting one resource within it.
4. In a calculation inside the helper, a [bracket](/bracket) and its mate group operations when no [rule](https://www.w3.org/TR/WGSL/#operator-precedence-associativity) says which comes first.
5. The [interface](https://www.w3.org/TR/WGSL/#resource-interface-of-a-shader) of the [entry](/entry) function includes resources used directly or through other functions, such as the inputs to compare.
6. The shader's [text](https://www.w3.org/TR/WGSL/#compute-shader-workgroups) says how many invocations form one [group](/group) called a workgroup.
7. The [invariant](/invariant) here requires every invocation in the workgroup to take part in that [act](https://www.w3.org/TR/WGSL/#uniformity) of waiting.
8. To count matches, each compute [invocation](/invocation), or run, can take its grid position as the [name](https://www.w3.org/TR/WGSL/#builtin-inputs-outputs) of the input that it has to check.
9. The [device](https://www.w3.org/TR/WGSL/#limits) sets a [limit](/limit) on how many invocations a workgroup can contain.
10. Each invocation can use private [memory](/memory), share a [resource](https://www.w3.org/TR/WGSL/#address-space) with its workgroup and read storage that other workgroups can also reach.
11. A helper function can add to the count but its [code](https://www.w3.org/TR/WGSL/#function-restriction) may [never](/never) call the helper itself, even indirectly.
12. A shared count of type `atomic<u32>` holds an unsigned whole [number](/number) in a [row](https://www.w3.org/TR/WGSL/#integer-types) of 32 bits.
13. The [scope](/scope) of the name for that count tells us which [part](https://www.w3.org/TR/WGSL/#declaration-and-scope) of the shader can use the name.
14. A [shader](/shader) is a [program](https://www.w3.org/TR/WGSL/#shader-stages-sec) that runs at the vertex, fragment or compute stage.
15. If the helper adds a [value](https://www.w3.org/TR/WGSL/#:~:text=WGSL%20has%20very%20limited%20implicit%20conversions) of another numeric type, the [statement](/statement) usually needs an explicit conversion first.
