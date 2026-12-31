↑ [part](/part)  
↑ [group](/group)  
**quotient**  
↓ Latin quot

A quotient is a [group](/group) of strings in which two count as one if a facet gives both the same answer.

1. [latin](/latin): Quot meant how many, and a quotient was first the result of a division.
2. Its [predicate](/predicate) is an [equivalence](/equivalence), which asks about two strings, while the one of a refinement asks about a single one.
3. Each [bit](/bit) of the answer can cut every [class](/class) in two, so ten bits give at most 1024 of them.
4. The [invariant](/invariant) forbids a [step](/step) to give different results for two strings that count as one.
   - [lean-lang.org/doc/reference/latest/The-Type-System/Quotients/](https://lean-lang.org/doc/reference/latest/The-Type-System/Quotients/#:~:text=In%20particular%2C%20all%20functions%20from%20a,that%20they%20respect%20the%20equivalence%20relation.): “In particular, all functions from a quotient type must prove that they respect the equivalence relation.”
5. A comparison that asks only for nearness makes none, because a [path](/path) of small differences can lead from any string to any other.
6. A [facet](/facet) also draws a [refinement](/refinement) if it gives some strings no answer, because such a string belongs to no class.
7. It joins strings that [equality](/equality) keeps apart, so a [proof](/proof) about equality says nothing about it yet.

Where others use the word:

1. [dl.acm.org/doi/10.1145/3632869](https://dl.acm.org/doi/10.1145/3632869) says “A key difficulty to wider adoption of quotient types lies in the significant burden of proof-obligations that arises from their use.”. Each step on a quotient needs a proof that it treats all members of a class alike. The authors let a program find it. With a facet that a program can run, a trial on many strings finds most mistakes without a proof, but it does not replace one.
2. [dl.acm.org/doi/10.1145/3776665](https://dl.acm.org/doi/10.1145/3776665) says “Subtypes allow us to express predicates that must hold on construction, while quotient types allow us to express equations that must hold on elimination.”. Construction means that somebody makes a value, and elimination that somebody uses it. So a refinement is checked at the entrance and a quotient at the exit. A program that keeps both can neither take in a wrong string nor treat two equal ones differently.
