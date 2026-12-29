[WGSL](https://www.w3.org/TR/WGSL/)  
    [Language](/language) in which a shader tells a graphics processor what to do

[shader](/shader)  
    [Program](https://www.w3.org/TR/WGSL/#shader-stages-sec) with one of three kinds of start  
    [Rule](https://www.w3.org/TR/WGSL/#function-restriction) that no function may call itself

[limit](/limit)  
    [Number](https://www.w3.org/TR/WGSL/#limits) that says how much of each thing a shader may use

[invariant](/invariant)  
    [Rule](https://www.w3.org/TR/WGSL/#uniformity) about steps that must happen in all runs alike

[group](/group)  
    [Group](https://www.w3.org/TR/WGSL/#compute-shader-workgroups) of runs whose size stands in the text of the shader

[memory](/memory)  
    [Place](https://www.w3.org/TR/WGSL/#address-space) that one run sees or one workgroup or all runs

[atomic](/atomic)  
    [Step](https://www.w3.org/TR/WGSL/#atomic-builtin-functions) on a shared number that no other run can see half done

[entry](/entry)  
    [Group](https://www.w3.org/TR/WGSL/#resource-interface-of-a-shader) of all resources that the functions of one shader name

[scope](/scope)  
    [Part](https://www.w3.org/TR/WGSL/#declaration-and-scope) of a text in which a name keeps its meaning

[binding](/binding)  
    [Number](https://www.w3.org/TR/WGSL/#resource-interface) of a group and of a place in it that lead to a resource

[invocation](/invocation)  
    [Number](https://www.w3.org/TR/WGSL/#builtin-inputs-outputs) that says which run this one is

[bracket](/bracket)  
    [Rule](https://www.w3.org/TR/WGSL/#operator-precedence-associativity) that a line needs brackets where two signs have no fixed order

[type](/type)  
    [Group](https://www.w3.org/TR/WGSL/#integer-types) of values with 32 bits for whole numbers without a sign  
    [Rule](https://www.w3.org/TR/WGSL/#:~:text=WGSL%20has%20very%20limited%20implicit%20conversions) that a value seldom changes its type unless the text says so

[barrier](/barrier)  
    [Step](https://www.w3.org/TR/WGSL/#sync-builtin-functions) at which the runs of a workgroup wait for each other
