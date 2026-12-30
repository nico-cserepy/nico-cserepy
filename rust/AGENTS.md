[Rust](https://www.rust-lang.org) is a [language](/language) that catches many mistakes before a program runs.

1. Rust enforces an [invariant](/invariant) with the [rule](https://doc.rust-lang.org/book/ch06-02-match.html#matches-are-exhaustive) that a `match` must cover every possible input.
2. With overflow checks enabled, Rust stops a calculation that adds one to the largest [number](https://doc.rust-lang.org/book/ch03-02-data-types.html#integer-types) allowed by an integer type's [limit](/limit).
3. During the build a [macro](/macro) can write [code](https://doc.rust-lang.org/book/ch20-05-macros.html#the-difference-between-macros-and-functions) that Rust will check along with the rest.
4. A [proof](/proof) about ownership can use Rust's rule that each [value](https://doc.rust-lang.org/book/ch04-01-what-is-ownership.html#ownership-rules) has one owner at a time.
