↑ [part](/part)  
↑ [group](/group)  
↑ [system](/system)  
↑ [archetype-system](/archetype-system)  
**Lean**

[Lean](https://lean-lang.org) is an [archetype-system](/archetype-system) for proofs, in which a small program checks each step from the first rules to the last statement.

- [Lean (proof assistant)](https://en.wikipedia.org/wiki/Lean_(proof_assistant)#:~:text=Lean%20is%20a%20proof%20assistant%20and%20a%20functional%20programming%20language.): “Lean is a proof assistant and a functional programming language.”

1. Each [rule](/rule) for types is an [archetype](/archetype) there, and so are three statements that nobody proves, because everything else is built from them.
   - [lean-lang.org/doc/reference/latest/Axioms/](https://lean-lang.org/doc/reference/latest/Axioms/#:~:text=They%20can%20also%20be%20used%20to,that%20are%20known%20to%20be%20consistent.): “They can also be used to adopt reasoning principles that can't otherwise be accessed in Lean's type theory; Lean itself provides three such axioms that are known to be consistent.”
2. Its [calculus](/calculus) makes types [inductive](/inductive) too, so a number or a list begins with a few first values and grows by steps.
   - [Lean (proof assistant)](https://en.wikipedia.org/wiki/Lean_(proof_assistant)#:~:text=It%20is%20based%20on%20the%20calculus,developed%20with%20the%20Rocq%20theorem%20prover.): “It is based on the calculus of constructions with inductive types, the foundational type theory developed with the Rocq theorem prover.”
3. In a proof each [recursion](/recursion) has to end, so this part of Lean cannot say everything that a [computer](/computer) can do.
   - [Total functional programming](https://en.wikipedia.org/wiki/Total_functional_programming#:~:text=These%20restrictions%20mean%20that%20total%20functional%20programming%20is%20not%20Turing%2Dcomplete.): “These restrictions mean that total functional programming is not Turing-complete.”
4. An ordinary [program](/program) in Lean may run for ever, but then no [proof](/proof) can look inside of it.
   - [lean-lang.org/doc/reference/latest/Definitions/Recursive-Definitions/](https://lean-lang.org/doc/reference/latest/Definitions/Recursive-Definitions/#:~:text=While%20most%20Lean%20functions%20can%20be,unsafe%20cannot%20be%20meaningfully%20reasoned%20about.&text=Partial%20functions%20are%20not%20required%20to,does%20not%20attempt%20to%20do%20so.): “While most Lean functions can be reasoned about in Lean's type theory as well as compiled and run, definitions marked partial or unsafe cannot be meaningfully reasoned about.” “Partial functions are not required to demonstrate termination, and Lean does not attempt to do so.”
