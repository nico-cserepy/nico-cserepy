[Sign](/sign) that divides a number by another before a predicate compares it.  
[keyword](/keyword): [Keyword](/keyword) that gives each of two compared numbers a divisor of its own.  
[limit](/limit): [Sign](/sign) whose divisors must both be greater than zero.  
[number](/number): [Sign](/sign) that multiplies each side with the divisor of the other so that no step divides.  
term: Word for through or by means of in Latin.  
term: Word for by means of in English since the 1580s.

[code](/code)  
```rust
[number another] $sign:tt (number $than:tt another) => [number another piece other] $sign (number * other $than another * piece)
[number another] $sign:tt (another $than:tt number) => [number another piece other] $sign (another * piece $than number * other)
```
