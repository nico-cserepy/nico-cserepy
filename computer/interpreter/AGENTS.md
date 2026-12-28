An interpreter is a program that translates between a person and a computer and acts as an [agent](/agents) for both.

# Dictionary

In the dictionary, an interpreter can be a [program](https://en.wiktionary.org/wiki/interpreter) that carries out the instructions of another program. This is the sense chosen here. The word can also stand for a [translator of spoken words](https://dictionary.cambridge.org/dictionary/english/interpreter) or for a [performer](https://dictionary.cambridge.org/dictionary/english/interpreter), who shows in a certain way how a work is to be understood. These two senses are not meant.

The word with the nearest sense is [*compiler*](https://en.wiktionary.org/wiki/compiler). A compiler translates, too, but it does so beforehand.

# Etymology

*Interpreter* goes back to the Latin [*interpres*](https://en.wiktionary.org/wiki/interpreter), which means *go-between*.

# Usage

Other people use the word as well, and not all of them mean a program.

## Python

Python is a programming language. Its interpreter shows a [prompt](https://docs.python.org/3/tutorial/interpreter.html), a sign that it is ready for the next command. This is the meaning here.

## Shell

A shell is a program that takes a [command](https://www.gnu.org/software/bash/manual/html_node/What-is-a-shell_003f.html) as a line of text and has the computer carry it out. It is also called a command interpreter. This is the meaning here, too.

## Court

In a court, an interpreter is a person who translates what is said. In California, a rule for them [forbids any omission](https://courts.ca.gov/cms/rules/index/two/rule2_890). This is another meaning, because no computer takes part. But the duty to leave nothing out is the same here.

# Agent

The example is an interpreter that stands between a person and a computer. It takes a command from the one and brings back an answer from the other.

## Two principals

The interpreter has two [principals](/agents/principal), the person and the computer. The person decides what they want, and the computer decides who may use its parts. The interpreter needs the consent of both.

## Translation

The two principals have two languages. The person speaks in everyday words, and the computer needs lines that leave nothing open. The interpreter translates the command into such a line and the answer back into words.

## Refusal

The computer can refuse a command. The refusal is an answer, too, and the interpreter brings it back like any other. It does not override the refusal or look for a way around it.

## Loss

Sometimes a part of the meaning is lost in the translation, because the other language has nothing for it. Then the interpreter reports the loss, so that the person knows what is missing.

# Limit

```rust
weight > 20.0
```

A person says that a weight over 20 kilograms is too high. The interpreter translates this into a [statement](/language/statement), a line of Rust that gives a word its value. The word “over” becomes the sign `>`, which means “more than”. `weight` is the number of kilograms, and `20.0` is the limit.

The answer is a yes or no. A weight of 21 kilograms is above the limit, so the answer is yes. A weight of exactly 20 kilograms is not above it, so the answer is no.

# Gap

A gap is something that the words or the line leave open.

## Unit

The line `weight > 20.0` omits the unit. For the computer, 20.0 is only a number, and it could stand for pounds as well. So the sentence beside the line has to say that kilograms are counted.

## Missing value

A missing value is not zero. If nobody has given the weight, it is unknown. With a zero in its place, the line would answer no, as if somebody had weighed the thing.

## Assumption

If the interpreter fills a gap itself, it makes an assumption. It reports this together with the answer, so the person can correct it.

## Harm

If a wrong assumption could do harm, the interpreter does not make one. It puts a question to the person and waits for the reply.

# Comparison

```rust
expected == answered
```

A comparison shows whether a paragraph and its statement say the same. A [reader](/language/reader) gets the paragraph and works out the answer from it, and this is `expected`. The computer gets the statement, and its answer is `answered`. The sign `==` asks whether the two are equal.

## Boundary

The boundary is the point where the answer changes, here 20 kilograms. A difference shows most easily where the weight is equal to the limit. If the reader takes “over 20” to include 20, they expect a yes. The statement answers no, so the comparison fails.

## Explanation

The reader adds an explanation, which gives the reason for the expected answer. It shows how they have understood the paragraph. If the two answers differ, it helps to find the word that caused this.

## Disagreement

In a disagreement, neither the reader nor the computer is right automatically. The person decides which meaning was intended. Then the paragraph or the statement is changed.

# Compatibility

A new version of an interpreter is compatible if it still understands what was written for the old one.

## Old result

An unchanged file gives the same result as before. If the line `weight > 20.0` has answered no for 20 kilograms, the new version answers no as well.

## Untested case

A [test](/computer/test) shows this only for the cases that were tried. For an untested case, it is still open whether the old result holds.

## Standard

If there is already a standard for something, the interpreter reuses it. So other programs that follow the same standard can understand it, too.

## Operation

An operation is something that the interpreter can have the computer do. A new version can bring a new operation, but this gives nobody a new permission. What was forbidden before is still forbidden.

## Permission change

A change of a permission is an [effect](/agents/effect), a step that needs the principal's yes. So it needs an approval of its own, even if the new version is compatible in everything else.

# Record

[Git](/git) records the versions of both the paragraph and the statement. So everybody can see later which words belonged to which line.

## Hash

A [hash](/git/hash) is a number calculated from the bytes, the small units that a file is made of. It shows whether the bytes are still the same. It does not show what they mean.

## Opposite meaning

If the paragraph says “over” and the statement says `weight < 20.0`, the two have opposite meanings. Git records them all the same, and their hashes are correct. Only a comparison of the answers finds the mistake.

# Compiler

A compiler translates a whole program beforehand, and the result can be used later without it. An interpreter is there while the program is being carried out, and passes on one instruction after another.

## Intermediate form

Many compilers do not translate directly into the language of one machine. They first make an [intermediate form](https://aosabook.org/en/v1/llvm.html), which lies between the two languages. From it, they make the form for the target, the kind of machine that is to carry out the program. So one intermediate form can serve several targets.
