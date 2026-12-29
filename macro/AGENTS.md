A macro is a [rule](/rule) that a build uses to turn a short text into longer code.  
The [bracket](/bracket) around them keeps both together when the code becomes a [part](/part) of longer code.  
A macro can use another one, so a [build](/build) ends only if some [step](/step) leaves no macro in the code.  
In the example below the [name](/name) `reader` stands for a macro that puts `|` between two parts.  
The computer never sees the macro, because the [program](/program) holds only the longer [text](/text).  
The [sign](/sign) `|` in the code makes a [statement](/statement) that is true if either part is true.  
The term comes from a Greek word for long and has meant a short command that stands for many since 1959.

[code](/code)  
```rust
macro_rules! reader { ($human:expr, $computer:expr) => { ($human | $computer) } }
```
