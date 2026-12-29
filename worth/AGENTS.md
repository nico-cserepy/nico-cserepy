[Predicate](/predicate) that says yes if a choice earns more progress than the best alternative in the same time.

1. [predicate](/predicate): [Predicate](/predicate) that says no when 120 seconds of hunting and a quest each earn 720 points.
2. [predicate](/predicate): [Predicate](/predicate) that breaks a tie in favor of a quest if its reward saves one second worth 6 points.
3. [predicate](/predicate): [Predicate](/predicate) that accepts 900 points for a quest when hunting earns 720 points in the same time.
4. [predicate](/predicate): [Predicate](/predicate) that says yes only if `experience > journey * pace`.
5. [processor](/processor): [Work](/work) that compares keeping a reward with selling it to pay for other purchases.
6. [processor](/processor): [Work](/work) that counts only the purchases that a character can afford when they come due.
7. [processor](/processor): [Work](/work) that skips a spell which saves 5 seconds if its price rules out a horse which saves 100 seconds.
8. [Work](/work) that a graphics [processor](/processor) can do for many plans of purchases at once.
9. term: [Value](/value) or price of a thing in Old English under the name weorþ.
10. term: [Thing](/thing) whose amount has the same value as another thing in Old English.
11. term: [Value](/value) in the sense of high quality in English since about 1200.
12. term: [Value](/value) of a thing in money in English today.
13. term: Word whose old sense of value fits because the predicate compares what two choices earn in the same time.
14. [value](/value): [Predicate](/predicate) that asks whether a quest earns more experience than a series of fights in the same time.
15. [value](/value): [Predicate](/predicate) that counts both the time spent on fighting and the time spent on resting between fights.
16. [value](/value): [Predicate](/predicate) with 720 points to beat if fights earn 6 points of experience per second for 120 seconds.

[code](/code)  
```rust
experience > journey * pace
```
