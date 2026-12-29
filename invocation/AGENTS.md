An invocation is an [event](/event) in which a function such as a predicate runs once.

1. [latin](/latin): [Vocare](/vocare) meant to call, and invocare meant to call upon someone.
2. [limit](/limit): [Event](/event) that has a member to work on only if `place < members`.
3. The [number](/number) of an invocation does not determine the [order](/order) in which invocations start.
4. Many invocations can test the rows of a [table](/table) in [parallel](/parallel) if each reads only its own row.
5. In a compute [shader](/shader) each invocation can read its [place](/place) in the grid as `global_invocation_id`.
6. Each invocation of a [predicate](/predicate) gives a yes or a no for one input.

[code](/code)  
```rust
place < members
```
