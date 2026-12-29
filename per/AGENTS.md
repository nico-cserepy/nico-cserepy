[per](/per)  
    [Sign](/sign) that divides a number by another before a predicate compares it

[term](/term)  
    [Word](/word) for through or by means of in Latin  
    [Word](/word) for by means of in English since the 1580s

[number](/number)  
    [Sign](/sign) that multiplies each side with the divisor of the other so that no step divides

[limit](/limit)  
    [Sign](/sign) whose divisors must both be greater than zero

[keyword](/keyword)  
    [Keyword](/keyword) that gives each of two compared numbers a divisor of its own

[code](/code)  
```rust
[number another] $sign:tt (number $than:tt another) => [number another piece other] $sign (number * other $than another * piece)
[number another] $sign:tt (another $than:tt number) => [number another piece other] $sign (another * piece $than number * other)
```
