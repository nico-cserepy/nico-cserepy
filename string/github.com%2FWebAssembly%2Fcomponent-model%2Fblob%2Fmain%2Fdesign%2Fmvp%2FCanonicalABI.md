Strings are loaded from two pointer-sized values: a pointer (offset in linear memory) and a number of code units.

A pointer is the address of the first symbol, and the code units give the length. So a string has no type of its own inside a component, and two integers lead to it.
