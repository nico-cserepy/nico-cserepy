[Predicate](/predicate) that says yes if the time a spell saves in combat and eating outweighs the extra time spent drinking.  
[fight](/fight): [State](/state) in which the fighter can drink while eating so only the extra time counts.  
[predicate](/predicate): [Predicate](/predicate) that compares the seconds saved by damage with the seconds spent restoring power.  
[predicate](/predicate): [Predicate](/predicate) that counts damage from a burn only while the opponent lives.  
term: Word for settling an account from Old French paier.

[code](/code)  
```rust
let onslaught = blows + maul;
let payload = impact + scald * min(duration, life / onslaught);
let missed = select(1.5 * shooting, 1.25 * casting, casting > 0.0);
let gain = ((payload - missed * blows) / onslaught) * (1.0 + 0.9 * danger / food);
let deficit = select(0.0, (capacity - reserve) / water, water > 0.0);
let refill = select(0.0, cost / water, water > 0.0);
let delay = min(refill, max(0.0, deficit + refill - (full - health) / food));
gain > delay
```
