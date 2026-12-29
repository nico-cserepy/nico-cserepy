[Number](/number) that a fixed rule calculates from a content so that the same content always has the same number.

1. [code](/code): [Step](/step) that repeats seven small functions 64 times for every 64 bytes.
2. [name](/name): [Name](/name) that nobody has to choose.
3. [Work](/work) that a graphics [processor](/processor) does fast because many contents do not wait for each other.
4. [same](/same): [Number](/number) that two different contents could share although nobody has found such a pair.
5. term: [Act](/act) of chopping in French under the name hacher.
6. term: [Row](/row) of chopped pieces of meat in English since the 17th century.
7. term: [Number](/number) for a content in computing at the latest since 1979.

[code](/code)  
```rust
fn turn(x: u32, n: u32) -> u32 { return ((x >> n) | (x << (32 - n))); }
fn choice(x: u32, y: u32, z: u32) -> u32 { return (z ^ (x & (y ^ z))); }
fn majority(x: u32, y: u32, z: u32) -> u32 { return ((x & y) | (z & (x | y))); }
fn early(x: u32) -> u32 { return (turn(x, 7) ^ turn(x, 18) ^ (x >> 3)); }
fn late(x: u32) -> u32 { return (turn(x, 17) ^ turn(x, 19) ^ (x >> 10)); }
fn upper(x: u32) -> u32 { return (turn(x, 2) ^ turn(x, 13) ^ turn(x, 22)); }
fn lower(x: u32) -> u32 { return (turn(x, 6) ^ turn(x, 11) ^ turn(x, 25)); }
```
