↑ [part](/part)  
↑ [group](/group)  
↑ [row](/row)  
↑ [text](/text)  
↑ [definition](/definition)  
**recursion**  
↓ Latin currere

A recursion is a [definition](/definition) that contains its own heading.

- [Recursion](https://en.wikipedia.org/wiki/Recursion#:~:text=Recursion%20occurs%20when%20the%20definition%20of,simpler%20or%20previous%20version%20of%20itself.): “Recursion occurs when the definition of a concept or process depends on a simpler or previous version of itself.”

1. [latin](/latin): Currere meant to run, and recurrere meant to run back.
2. It ends if each [step](/step) asks about something strictly smaller, because no such [path](/path) goes on for ever.
   - [lean-lang.org/doc/reference/latest/Definitions/Recursive-Definitions/](https://lean-lang.org/doc/reference/latest/Definitions/Recursive-Definitions/#:~:text=Because%20every%20type%2Dcorrect%20use%20of%20a,is%20evidence%20that%20the%20function%20terminates.&text=Structurally%20recursive%20functions%20are%20those%20in,structurally%20smaller%20term%20than%20the%20argument.): “Because every type-correct use of a recursor is guaranteed to avoid infinite regress, this translation is evidence that the function terminates.” “Structurally recursive functions are those in which each recursive call is on a structurally smaller term than the argument.”
3. A [tree](/tree) is the simplest case, because each [part](/part) of it is a smaller tree.
4. If nothing gets smaller, a [compiler](/compiler) needs another proof that it is safe, because some such definitions lead to a [contradiction](/contradiction).
   - [lean-lang.org/doc/reference/latest/The-Type-System/Inductive-Types/](https://lean-lang.org/doc/reference/latest/The-Type-System/Inductive-Types/#:~:text=This%20restriction%20rules%20out%20unsound%20inductive,also%20ruling%20out%20some%20unproblematic%20ones.&text=The%20type%20Bad%20would%20make%20Lean%20inconsistent%20if%20it%20were%20not%20rejected%3A): “This restriction rules out unsound inductive type definitions, at the cost of also ruling out some unproblematic ones.” “The type Bad would make Lean inconsistent if it were not rejected:”
