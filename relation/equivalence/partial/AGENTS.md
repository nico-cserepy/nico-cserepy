↑ [part](/part)  
↑ [group](/group)  
↑ [row](/row)  
↑ [text](/text)  
↑ [statement](/statement)  
↑ [predicate](/predicate)  
**PER**  
↓ [relation](/relation) + [equivalence](/equivalence) + partial

[PER](https://en.wikipedia.org/wiki/Partial_equivalence_relation) is a [predicate](/predicate) about two values that says whether they count as the same, and a value that fails with itself belongs nowhere.

- [PER](https://en.wikipedia.org/wiki/Partial_equivalence_relation#:~:text=In%20mathematics%2C%20a%20partial%20equivalence%20relation,relation%20that%20is%20symmetric%20and%20transitive.): “In mathematics, a partial equivalence relation (often abbreviated as PER, in older literature also called restricted equivalence relation) is a homogeneous binary relation that is symmetric and transitive.”
- [github.com/leanprover/lean4/blob/master/src/Init/Data/BEq.lean](https://github.com/leanprover/lean4/blob/master/src/Init/Data/BEq.lean#:~:text=PartialEquivBEq%20%CE%B1%20says%20that%20the%20BEq,a%20partial%20equivalence%20relation%2C%20that%20is%3A): “PartialEquivBEq α says that the BEq implementation is a partial equivalence relation, that is:”

1. The [name](/name) misleads, because each [equivalence](/equivalence) is a PER too, the one that leaves nothing out.
   - [PER](https://en.wikipedia.org/wiki/Partial_equivalence_relation#:~:text=If%20the%20relation%20is%20also%20reflexive%2C,the%20relation%20is%20an%20equivalence%20relation.): “If the relation is also reflexive, then the relation is an equivalence relation.”
2. Its [class](/class) holds each [string](/string) that counts as the same as itself, and papers call it the domain of the PER.
   - [CIRT](https://arxiv.org/html/2611.20867v1#:~:text=Thus%2C%20the%20semantic%20counterpart%20of%20typing,is%20interpreted%20as%20the%20PER%20itself.): “Thus, the semantic counterpart of typing is membership in the domain of the PER, and equality is interpreted as the PER itself.”
3. A function belongs somewhere only if it keeps the [rule](/rule) of a [quotient](/quotient), the same answer to all inputs that count as the same.
   - [PER](https://en.wikipedia.org/wiki/Partial_equivalence_relation#:~:text=Thus%2C%20the%20PER%20captures%20both%20the,the%20same%20function%20on%20the%20quotient.): “Thus, the PER captures both the idea of definedness on the quotients and of two functions inducing the same function on the quotient.”
4. Papers call the strictest one diagonal, and it is plain [equality](/equality), because there each different [symbol](https://arxiv.org/html/2611.20867v1#:~:text=Diagonal%20PER) counts.
5. [deprecation](/deprecation): A [facet](https://en.wikipedia.org/wiki/Partial_equivalence_relation#:~:text=Kernels%20of%20partial%20functions) that may give no answer always makes one and asks about only one value at a time.
