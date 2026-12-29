Exceed is a [predicate](/predicate) that says yes when the second number is greater than the first.  
Putting [never](/never) before exceed lets the second number reach the [limit](/limit) but go no further.  
With or without never, the [rule](/rule) says no if either [number](/number) is invalid.  
The term comes from the Latin word excedere for going beyond and has had that sense in English since the late fourteenth century.

[code](/code)  
```rust
[] () () => [number another] () (another > number)
[] (!) () => [number another] () (another <= number)
```
