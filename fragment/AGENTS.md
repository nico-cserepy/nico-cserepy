A fragment here is a [shader](/shader) that decides what a small part of a picture contributes at one point.

1. The [device](/device) can write that value into a [texture](/texture).
2. Each [invocation](/invocation) can return that [value](/value) or discard its part.
3. The [pipeline](/pipeline) can run this [program](/program) for several parts of a picture that cover the same point.
4. The term comes from the Latin word fragmentum for a piece broken off.
5. The program can use values from the [vertex](/vertex) shader to calculate a value at its own [place](/place).
