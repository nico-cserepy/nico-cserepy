↑ [part](/part)  
↑ [group](/group)  
↑ [space](/space)  
↑ [class](/class)  
**refinement**  
↓ Latin [finire](/finire) “setting a limit”

A refinement is a [class](/class) that one more predicate cuts out of a wider type.

- [Refinement type](https://en.wikipedia.org/wiki/Refinement_type#:~:text=In%20type%20theory%2C%20a%20refinement%20type,any%20element%20of%20the%20refined%20type.): “In type theory, a refinement type is a type endowed with a predicate which is assumed to hold for any element of the refined type.”

1. [latin](/latin): [Finire](/finire) meant to set a limit, and through the French fin for pure it led to fine and refine.
2. An [address](/address) is a [string](/string) that passes such a predicate, so a program can refuse every other string at once.
3. There is no [limit](/limit) to the [number](/number) of strings in it, although each one of them is finite.
4. A [compiler](/compiler) can look for a [proof](/proof) that a program never breaks the predicate, whatever input comes.
   - [Liquid Haskell](https://en.wikipedia.org/wiki/Liquid_Haskell#:~:text=Properties%20are%20verified%20using%20a%20satisfiability,such%20as%20the%20Z3%20Theorem%20Prover.): “Properties are verified using a satisfiability modulo theories (SMT) solver which is SMTLIB2-compliant, such as the Z3 Theorem Prover.”
5. Without a proof the [program](/program) has to ask the predicate again at each [event](/event).
6. A [language](/language) can get refinements later, because they only add a question and change no [step](/step) of a program.
   - [CIRT](https://arxiv.org/html/2611.20867v1#:~:text=A%20key%20aspect%20of%20refinement%20type,while%20leaving%20the%20operational%20semantics%20unchanged.): “A key aspect of refinement type systems is that refinements act as an annotation layer over an existing language: they enrich static checking while leaving the operational semantics unchanged.”

Where others use the word:

1. [arxiv.org/abs/2605.08369](https://arxiv.org/abs/2605.08369) says “refinements are either written in a separate specification language or treated as second-class annotations”. The authors put them into the types of Scala itself, so nobody has to keep two languages in mind. We go one step further in the same direction: the sentence of the dictionary is the predicate, and the program is made from it.

Where others use it together with another word: [refinement/string](/refinement/string)
