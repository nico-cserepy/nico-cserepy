↑ [part](/part)  
↑ [group](/group)  
↑ [row](/row)  
↑ [text](/text)  
↑ [statement](/statement)  
↑ [rule](/rule)  
**macro**

A macro is a [rule](/rule) that a build uses to turn a short text into longer code.

1. The [bracket](/bracket) around them keeps both together when the code becomes a [part](/part) of longer code.
2. A macro can use another one, so a [build](/build) ends only if some [step](/step) leaves no macro in the code.
3. In the example below the [name](/name) `reader` stands for a macro that puts `|` between two parts.
4. The computer never sees the macro, because the [program](/program) holds only the longer [text](/text).
5. The [symbol](/symbol) `|` in the code makes a [statement](/statement) that is true if either part is true.
6. Since 1959 the term, from the Greek makros for long, has meant one short [command](/command) that stands for many.

[code](/code)  
```rust
macro_rules! reader { ($human:expr, $computer:expr) => { ($human | $computer) } }
```
