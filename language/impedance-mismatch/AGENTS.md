An impedance mismatch is a poor fit between two languages: one of them makes a distinction that the other can express only with extra work.

# Etymology

*Impedance* comes from the verb [*impede*](https://en.wiktionary.org/wiki/impedance#Etymology), which means *to stand in the way*. So the word speaks of an opposition. [*Mismatch*](https://en.wiktionary.org/wiki/mismatch) is made up of *mis-*, which means *wrongly*, and *match*. Together, the two words say that things do not fit and that this makes something harder.

# Dictionary

In the dictionary, an impedance mismatch is a difficulty in [mapping objects](https://en.wiktionary.org/wiki/impedance_mismatch#Noun), which are units of data in a program, to another form. This is the sense chosen here, but here it covers every distinction that one language makes and the other does not.

The word with the nearest sense is *mismatch*, which stands for any [poor fit](https://dictionary.cambridge.org/dictionary/english/mismatch). An impedance mismatch is one between two languages.

*Impedance* alone can be a [hindrance](https://en.wiktionary.org/wiki/impedance#Noun) of any kind. In electricity, it is the [resistance to an alternating current](https://dictionary.cambridge.org/dictionary/english/impedance), a current that keeps changing its direction. These two senses are not meant.

# Usage

Other people use the word as well, and not all of them mean languages.

## Electronics

In electronics, a signal goes from a source to a receiver. If their impedances do not match, a part of the signal can come back as a [reflection](https://en.wikipedia.org/wiki/Impedance_matching). This is another meaning, because it is about a current and not about a language.

## Database

A relational database keeps its data in tables, while many programs keep theirs in objects. The difficulties between the two are called the [object–relational impedance mismatch](https://en.wikipedia.org/wiki/Object%E2%80%93relational_impedance_mismatch). This is close to the meaning here, because the same data has to be expressed in two ways.

## Programming

An idiom is a usual way of writing something in a language. An essay about the [idioms of dynamic languages](https://willcrichton.net/notes/idioms-of-dynamic-languages) deals with programming languages that check the kind of a value only while the program runs. What is easy to write in one language can be hard to write in another, and this is the meaning here.

# Translation

In the typical case, an [agent](/agents) translates a program from one programming language into another. The new program should do the same as the old one.

## Distinction

A language makes a distinction if it has different forms for two different things. If the other language has only one form for both, the translation cannot simply replace one form with the other.

## Extra work

The distinction can still be kept, but the agent has to build it from what the other language offers. This extra work is the impedance. How it arises can be seen in a single value.

# Count

The example is a count, which says how many things of one kind there are.

## Question

A program asks how many there are. The answer seems to be just a number, but there are two cases that are easily confused.

## Known zero

In the first case, the count is known, and it is zero. Somebody has counted and found nothing.

## Missing

In the second case, the count is missing. Perhaps nobody has counted, so there may be none or many. If a language has only a number for the count, a zero easily takes the place of the missing answer. Then it looks as if somebody had counted.

# Flag

A flag is a yes or no that is stored beside a value and says something about it. Not every language needs one for the count.

## Optional value

The programming language Rust has a form for an [optional value](https://doc.rust-lang.org/std/option/enum.Option.html), called `Option`. It is either `Some` and contains a value, or `None` and contains nothing. A known zero is `Some(0)`, and a missing count is `None`.

## Known

In a language without such a form, two values can do the same. `known` is the flag, and `value` is the number. For a known zero, `known` is true and `value` is 0. For a missing count, `known` is false, and the number in `value` means nothing.

# Test

A [test](/computer/test) compares an answer with an expected one. Here it shows whether the distinction has survived the translation.

## Round trip

In a round trip, the count is translated into the other language and back again. It should come back as it was, and whatever is different is the loss. Without the flag, a missing count becomes a zero and comes back as a known zero.

## Both cases

The agent tests both cases, the known zero and the missing count. The known zero comes back unchanged even without the flag, so this case alone does not reveal the loss. If both come back as they were, the distinction has been kept, but not for free.

# Cost

The cost is what the translation takes or gives up in order to keep the distinction.

## Runtime

The runtime is the time that a program takes to run. It can be the same in both languages, so whoever measures only the time may not notice the mismatch.

## Characters

The extra work shows in the text of the program. The flag has to be written down and asked about, and this takes more characters. They can be counted, but the count does not show everything.

## Guarantees

A guarantee is something that the language itself ensures. In Rust, a program cannot use an `Option` as a number without first dealing with the case `None`. With a flag, it can read `value` and forget to look at `known`. What the language ensured before now depends on the care of whoever writes the program.

# Choice

Whether this cost is acceptable depends on why the other language is used at all.

## Target

The target is the language into which the program is translated. It can be a requirement, for example because the program has to run where only this language is understood. Then the mismatch comes with the target, and the agent can only choose how to deal with it. Without this requirement, the program can stay in its first language.

## Principal

The choice belongs to the [principal](/agents/principal), for whom the agent acts. A program that runs just as fast and gives the right answers does not show which guarantee is gone. So the agent owes the principal a disclosure: it says which distinction the target lacks, what takes its place and what is lost.
