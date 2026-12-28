Python is a programming language whose files usually end in `.py`, and here it serves only for comparison.

# Dictionary

In the dictionary, Python is a [programming language](https://en.wiktionary.org/wiki/Python), and this is the sense chosen here. A python is also a [large snake](https://dictionary.cambridge.org/dictionary/english/python), and Python is a [serpent in a Greek myth](https://en.wiktionary.org/wiki/Python). These two senses are not meant.

The word with the nearest sense is [*interpreter*](https://en.wiktionary.org/wiki/interpreter). An interpreter is a program that carries out the lines of a language. Python is the language in which such lines are written.

# Etymology

The language is not named after the snake. When its inventor began to work on it, he was reading the [scripts of a comedy series](https://docs.python.org/3/faq/general.html), *Monty Python's Flying Circus*.

# Usage

Other people use the word for the same language, but they do different things with it.

## NumPy

NumPy is an extension of Python for tables of numbers. Its manual has a [translation for people who know MATLAB](https://numpy.org/doc/stable/user/numpy-for-matlab-users.html), another language for calculations. This is the meaning here, and the lines of two languages are compared here as well.

## pip

pip is a program that installs extensions for Python. It can also fetch them [from a repository](https://pip.pypa.io/en/stable/topics/vcs-support), for example one that is kept with [Git](/git). This is the meaning here, too.

## Syntax

Python can read its own lines as text. The module `ast` turns them into a [tree](https://docs.python.org/3/library/ast.html), which shows how the parts of a line belong together. This is the [syntax](/language/syntax) of the same language.

# Lookup

An [agent](/agents) that looks up a word may find a [statement](/language/statement), which is a line of Rust that gives the word its value. The same calculation can also be written as a line of Python.

## Translation

A translation puts the two lines side by side. Then a reader who knows only one of the languages can understand the other line, too.

## Comparison only

The agent uses the line of Python only for comparison. The value of the word still comes from the statement.

## Batch

A batch is a large number of equal calculations that do not wait for each other. It is work for the [graphics card](/computer/graphics-card) and not for the line of Python.

# Square

```rust
x * x
```

The example is the square of a number, which is the number multiplied by itself. If `x` is -3, the result is 9, because a negative number times a negative number is positive.

## Python

In Python, the square can be written as a power, `x ** 2`. The 2 is the exponent, which says how often the number is used as a factor. For -3, this line also gives 9.

## WGSL

[WGSL](https://www.w3.org/TR/WGSL) is a language for programs that run on a graphics card. It has a power as well, but this is not reliable if the base, the number that is multiplied, is negative. So the statement says `x * x`, which also works for -3.

# Operator

An operator is a sign or a word that calculates something from values. Python has its own list of [operators](https://docs.python.org/3/reference/expressions.html), and not all of them look the same in Rust.

## Decimal numbers

A decimal number has a point, such as 2.5. For such numbers, addition, multiplication and division have the same signs in both languages: `+`, `*` and `/`.

## Power

Python writes a power with two stars, as in `x ** y`. Rust has no such sign. For decimal numbers it uses the function `powf`, as in `x.powf(y)`.

## Floor division

Floor division divides and rounds down to a whole number. Python writes it with two slashes, so `7//2` gives 3. In Rust, `7 / 2` also gives 3 if both numbers are integers, which means whole numbers. The two agree for positive integers, but for negative ones they can differ.

## Conditional

A conditional takes one of two values, and a yes or no decides which. Python writes it as `a if c else b`. In a statement, the function `select` does this.

## Syntax tree

The syntax tree shows which values belong to which operator. In `a + b * c`, the multiplication is a part of the addition, so it is calculated first. A translation has to keep this tree, even if the signs change.

# Comparison

```rust
(python - card).abs() <= gap
```

The comparison says whether two results are close enough. `python` is the result from Python, and `card` is the one from the graphics card. `abs` removes the minus sign from their difference. `gap` is the largest difference that is allowed, here 0.000001.

## Bits

A bit is a place in the memory that holds a 0 or a 1. Python usually stores a decimal number in [64 bits](https://docs.python.org/3/tutorial/floatingpoint.html), and the graphics card uses 32 here. With fewer bits, a number has fewer digits.

## Example

Python has the result 1.00000001. The card cannot keep so many digits and has 1. The difference is 0.00000001, which is less than the gap, so the answer is yes.

## Mismatch

A mismatch is a pair of results for which the answer is no. If many pairs are compared, the mismatches are counted.

## Run

A [run](/computer/run) asks for more. There the results must have exactly the same bits, so a small gap is not enough. In the example, the comparison says yes, although the two numbers are not the same.

# Module

A module is a file with lines of Python that other lines can use. The name of the file ends in `.py`, and the part before this ending is the name of the module.

## Identifier

An [identifier](https://docs.python.org/3/reference/lexical_analysis.html) is a name that Python accepts in a line. It cannot contain a hyphen, because Python reads this sign as a minus. It cannot begin with a digit, either. So `graphics-card` is a good name for a folder here, but not an identifier.

## Version

A module can change, and the version says which state of it is meant. Whoever repeats a comparison needs to know the version, because another one could give another result.

## Installation

If an agent installs a module, this is an [effect](/agents/effect), a step that needs the yes of the [principal](/agents/principal). The approval comes before the installation.
