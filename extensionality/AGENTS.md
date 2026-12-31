↑ [part](/part)  
↑ [group](/group)  
↑ [row](/row)  
↑ [text](/text)  
↑ [statement](/statement)  
↑ [rule](/rule)  
**extensionality**  
↓ Latin [tendere](/tendere) “stretching”

Extensionality is a [rule](/rule) that counts two functions as equal if they give the same answer to every input.

- [Extensionality](https://en.wikipedia.org/wiki/Extensionality#:~:text=In%20logic%2C%20extensionality%2C%20or%20extensional%20equality%2C,they%20have%20the%20same%20external%20properties.): “In logic, extensionality, or extensional equality, refers to principles that judge objects to be equal if they have the same external properties.”

1. [latin](/latin): [Tendere](/tendere) meant to stretch, and extendere meant to stretch out.
2. So the answers are the [facet](/facet), and the [text](/text) of the function no longer counts.
   - [Extensionality](https://en.wikipedia.org/wiki/Extensionality#:~:text=It%20stands%20in%20contrast%20to%20the,definitions%20of%20objects%20are%20the%20same.): “It stands in contrast to the concept of intensionality, which is concerned with whether the internal definitions of objects are the same.”
3. With a [refinement](/refinement) it can lead to a [contradiction](/contradiction), because two functions can agree on the smaller class and differ outside of it.
   - [arxiv.org/abs/2103.02177v2](https://arxiv.org/abs/2103.02177v2#:~:text=While%20dependent%20type%20theories%20are%20typically,functional%20extensionality%20inconsistently%2C%20leading%20to%20unsoundness.): “While dependent type theories are typically consistent with functional extensionality axioms, refinement type systems with semantic subtyping treat naive phrasings of functional extensionality inconsistently, leading to unsoundness.”
   - [github.com/FStarLang/FStar/issues/1542](https://github.com/FStarLang/FStar/issues/1542#:~:text=Our%20SMT%20encoding%20of%20functional%20extensionality,allows%20for%20a%20proof%20of%20False.&text=The%20lemma_g_is_injective%20is%20clearly%20wrong%3A%20it,are%20extensionally%20equal%20for%20int%20arguments.): “Our SMT encoding of functional extensionality is currently unsound and allows for a proof of False.” “The lemma_g_is_injective is clearly wrong: it says any two int -> int functions that are extensionally equal on nat arguments, are extensionally equal for int arguments.”
