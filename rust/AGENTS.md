[Rust](https://www.rust-lang.org) is a [language](/language) that catches many mistakes before a program runs.  
Another [invariant](/invariant) follows from the [rule](https://doc.rust-lang.org/book/ch06-02-match.html#matches-are-exhaustive) that a `match` must cover every possible value of its input.  
With overflow checks on, adding one to the largest whole [number](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-types) a type can hold crosses its [limit](/limit) and can stop a test.  
During the build a [macro](/macro) can write [code](https://doc.rust-lang.org/book/ch20-05-macros.html#the-difference-between-macros-and-functions) that Rust will check along with the rest.  
As part of its [proof](/proof) of safe use, Rust checks that a reference cannot outlive the [value](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#ownership-rules) it points to.
