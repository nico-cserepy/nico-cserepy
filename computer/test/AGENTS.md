A test is a trial in which an answer is compared with an expected answer that was written down before.

# Dictionary

In the dictionary, a test can be a [trial](https://en.wiktionary.org/wiki/test), and this is the sense chosen here. It can also be an [exam](https://en.wiktionary.org/wiki/test) at a school, a [medical examination](https://dictionary.cambridge.org/dictionary/english/test) or a [match in cricket](https://en.wiktionary.org/wiki/test). These three senses are not meant.

The word with the nearest sense is [*check*](https://en.wiktionary.org/wiki/check). Here a [check](/agents/check) is a row of questions about a proposal. A test asks about one case, and its expected answer is already known.

# Etymology

*Test* goes back to [*testum*](https://en.wiktionary.org/wiki/test), a Latin word for a pot. Later the word stood for a pot in which metal was examined.

# Usage

Other people use the word as well, and not all of them know the answer beforehand.

## Python

Python is a programming language. Its tool `doctest` tries out the [examples in a manual](https://docs.python.org/3/library/doctest.html) and compares the results with what the manual shows. This is the meaning here.

## Rust

In the programming language Rust, a test is a piece of code that asks whether other code [gives the expected answer](https://doc.rust-lang.org/book/ch11-01-writing-tests.html). This is the meaning here, too.

## Experiment

In an A/B test, people get [two versions](https://en.wikipedia.org/wiki/A/B_testing) of something, and somebody observes which one works better. This is another meaning, because no expected answer is needed.

# Remaining

```rust
health - damage
```

The example is a [hero](/game/hero) who is hit by an [enemy](/game/enemy). This [statement](/language/statement) says how much [health](/game/health) the hero has left after the [damage](/game/damage) of the hit. `health` is the number of points before the hit, and `damage` is the number of points that the hit takes away.

## Hit

The statement has one case, which is called `hit`. A case consists of given values and an expected answer. Given are a health of 11 and a damage of 10, and the expected answer is 1. The statement calculates 11 minus 10 and also gets 1, so it passes the test.

# Survival

```rust
health > damage
```

This line says whether the hero survives the hit. The sign `>` means “more than”, so the answer is not a number but a yes or no. The line has two cases.

## Above

Given are a health of 11 and a damage of 10. The health is above the damage, so the expected answer is yes. The hero survives with one point.

## Equal

Given are a health of 10 and a damage of 10. The two are equal, so the expected answer is no. The hero has no health left and is defeated.

# Verdict

```rust
answer == expected
```

The verdict says whether a test is passed. `answer` is what the statement gives for the given values, and `expected` is the expected answer. The sign `==` asks whether the two are equal. If they are, the test is passed.

## Mismatch

Suppose the line for survival were `health >= damage` by mistake. The sign `>=` means “at least”, so for 10 and 10 the answer would be yes. The expected answer is no, and this is a mismatch. The report contains the name of the case, `equal`, the given values, the answer and the expected answer.

## Path

The folder `example` lies beside the statement that it belongs to. In it, each case has a folder with its name. The whole case stands in the paths, such as `survival/example/equal/given/health/10.0`. The file at the end of each path is empty.

## Program

A program can do this work. It finds the cases by looking for folders called `example`. It passes the given values to the statement as arguments, which are values from outside. Then it compares the answer with the expected one. The name of the case shows which verdict belongs to which case.

# Reader

A test can also show whether a text says the same as its statement. This needs a [reader](/language/reader), who works out the answer from the text.

## First pass

In the first pass, the reader gets only the prose. The statement and the expected answers are hidden. So the reader's answer can only come from the sentences.

## Prediction

The reader gets the given values of a case and writes down a [prediction](/agents/prediction) before the answer of the statement is known. The prediction serves as the expected answer. The case is independent, which means that it is not taken from the examples in the folder.

## Near boundary

A boundary is the point where the answer changes from yes to no. Near it, the reader gets a pair of cases, one on each side. For survival, the health is just above the damage in one case and equal to it in the other. If the prose is vague about equal numbers, this pair shows it.

## Real case

The reader also gets a real case. It comes from a [fight](/game/fight) that took place and was not invented for the test.

## Second pass

In the second pass, the reader sees the statement, too. Now they can compare it with the prose and say whether both mean the same.

## Disagreement

If the prediction and the answer differ, the mistake can be in the prose or in the statement. The [principal](/agents/principal) decides which of them is right.

## Revision

After a revision of the text, a fresh reader does the test. The earlier reader has already seen the statement, so their prediction would no longer come from the prose alone.

# Trial

A trial can also have an unknown answer. Then there is nothing to compare, and somebody observes what happens. Such a trial is useful, but it is not a test in the sense of this text.

## Check

A check can be tried out on an existing proposal. The proposal has no example, so nobody has written down which answer the check should give. Somebody has to look at the answer and judge it.

## Rubric

A rubric is a list of points by which something is judged. A person goes through the points and decides, because no line can compare the result with an expected answer.

## Own use

Publishers can use what they have published themselves. For this they take the public version, which is the one that everybody else gets. So they observe the same things as the other users.

# Limit

A test can show that there is an error, but [not that there is none](https://www.cs.utexas.edu/~EWD/transcriptions/EWD03xx/EWD340.html).

The wrong line `health >= damage` passes the case `above`, because 11 is at least 10. With this case alone, the error would be missed. Only the case `equal` finds it. In the same way, another error can stay hidden in a case that nobody has written down.
