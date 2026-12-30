↑ [group](/group)  
↑ [part](/part)  
↑ [sign](/sign)  
↑ [word](/word)  
**per**

Per is a [word](/word) that tells a reader to divide one number by another before a comparison.

1. In a [definition](/definition) the [keyword](/keyword) per lets the reader divide the two numbers by different numbers.
2. The [macro](/macro) multiplies each [number](/number) by the number that would divide the other and compares without dividing.
3. The [rule](/rule) requires both numbers used for dividing to be positive so that multiplying by both preserves the [order](/order).
4. The term comes from Latin, where it had the [meaning](/meaning) through, and has meant by means of in English since the 1580s.

[code](/code)  
```rust
[number another] $sign:tt (number $than:tt another) => [number another piece other] $sign (number * other $than another * piece)
[number another] $sign:tt (another $than:tt number) => [number another piece other] $sign (another * piece $than number * other)
```

Everything here that grew from it:

1. English [priority](/priority)
