A proof is a row of steps with which even a [reader](/language/reader) who doubts a claim can check that it is true.

# Dictionary

In the dictionary, a proof can be an [argument made of steps](https://dictionary.cambridge.org/dictionary/english/proof) that shows that something is true. This is the sense chosen here. The word can also stand for evidence, a fact that speaks for something. In printing, a proof is a [trial print](https://en.wiktionary.org/wiki/proof). These two senses are not meant.

# Etymology

*Proof* comes through the Old French *prove* from the Latin [*proba*](https://en.wiktionary.org/wiki/proof). The English verb *prove* goes back to a Latin word that means [*to test*](https://en.wiktionary.org/wiki/prove).

# Usage

Other people use the word as well, and not all of them mean that a claim is true.

## Mathematics

In mathematics, a proof is a [deduction](https://en.wikipedia.org/wiki/Mathematical_proof): each step follows from what is already accepted, and the last one is the claim. This is the meaning here.

## Lean

Lean is a programming language in which people write proofs that a computer checks. A claim is called a [proposition](https://lean-lang.org/theorem_proving_in_lean4/Propositions-and-Proofs) there, and it is a type, which is a kind of value. A proof is a value of this type. This is close to the meaning here.

## Credential

In a [credential](/agents/credential), the proof can be a [signature](https://www.w3.org/TR/vc-data-integrity), which the signer makes with a secret key. It shows that the holder of this key has signed. It does not show that the signed claim is true, so this is another meaning.

# Claim

The claim is the sentence that is to be proved. The example is a claim about the folder [`game/interrupt`](/game/interrupt): every [name](/language/name) in it has a heading in the text, and every heading has a name. A [statement](/language/statement) can express this claim, and the proof has to show that its value is yes.

## Reader

The reader may doubt the claim. The proof does not ask for their trust, but gives them steps that they can check one by one.

## Finding

Finding a proof can take a long search. Checking it is another task, and it belongs to the reader. They do not have to search, because the steps lie before them.

# Agreement

```rust
names == headings
```

This line is the claim about the folder. The sign `==` means “is equal to”. The [check](/agents/check) of a proposal asks the same question.

## Names

`names` are the words directly in the folder. No two of them are the same. An ordinary file counts as well as a folder. Three things do not count: the file with the text, the README, which is only a link to it, and every folder that has a text of its own.

## Headings

`headings` are the headings of the highest level. A capital counts as a small letter and a space as a hyphen. So the heading “Earth Shock” fits the name `earth-shock`.

## Sorted lists

Both lists are sorted, so the order in the text does not matter. A repeated heading stays in its list twice. Then the lists are not equal, because each name occurs only once.

## Both directions

The line is true only if nothing is missing on either side. A name without a heading makes it false, and so does a heading without a name.

# Steps

The proof goes from a premise by a rule to a conclusion. Whoever accepts the first two has to accept the third.

## Premise

A premise is what the proof starts from. Here it says that the names and the headings come from the same version of the folder.

## Rule

The rule says when two lists are equal. They must have equal length, and in each pair the two words at the same place must be the same. If both are true, the whole lists are equal.

## Conclusion

The reader compares the lengths and then pair after pair. If they find no difference, the answer is yes, and the claim is proved.

## Program

A program can carry out the same steps. Whoever doubts the result can repeat them and does not have to believe anybody.

# Witness

A witness is a single thing that shows that something exists. The name `earth-shock` and its heading “Earth Shock” are such a pair. This one pair proves that the folder has at least one name with a heading. For this smaller claim, nobody has to look at the other names.

# Mistake

A proof can fail, and it can also be taken for more than it shows.

## Evidence

One pair that fits is only evidence for the claim about the whole folder. It speaks for the claim, but another name may still lack its heading.

## Counterexample

A counterexample is a single case that makes a claim false. In a copy of the text, the heading “Kick” is missing, but the folder still has the name `kick`. This one name is enough to refute the claim for the copy.

## Wrong commit

A commit is one recorded version of all the folders. If the names come from one commit and the headings from another, the premise is false. Then the steps prove nothing about either version, even if the two lists are equal.

## False text

The headings can all be right while a sentence below them is false. The proof is about the headings only.

# Commit

[Git](/git) can show that a file belongs to a certain commit, for example the text in `game/interrupt`. For this, the reader has to know the [hash](/git/hash) of the commit already. A hash is a number that is calculated from a content.

## Folder chain

The commit contains the hash of the top folder. In Git, the list of what is in a folder is called a [tree](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects), and it gives the hash of each entry. So a chain leads from the commit through the top folder, `game` and `interrupt` to the file.

## Check

The reader calculates the hash of each object in the chain: the commit, every tree and the file. Each result has to be the number that the object before it gives, and the first has to be the known hash.

For every folder on the way, the reader needs the whole tree, because its hash is calculated from all of it.

## Collision

In a collision, two different contents have the same hash. The proof assumes that there is none. This is an assumption, and the steps do not show it.

# Other name

Whoever shows the chain to `interrupt` also shows other names. The tree of `game` contains its siblings, such as [`purse`](/game/purse), and the reader sees them.

## Omission

If somebody leaves `purse` out, the tree is incomplete and has another hash. It no longer fits the commit, and the reader notices the omission. This, too, assumes that there is no collision.

## Before the commit

A name that is to stay hidden has to be replaced before the commit. A salted hash can take its place. It is calculated from the name and a salt, a random string that is kept secret. Without the salt, the reader cannot test a guess.

## Analogy

Credentials offer an analogy. In [selective disclosure](https://www.rfc-editor.org/rfc/rfc9901.html), the holder shows some of the signed claims, and salted hashes stand for the others.

# Zero knowledge

A [zero-knowledge proof](https://en.wikipedia.org/wiki/Zero-knowledge_proof) shows that a claim is true and reveals nothing beyond that. The claim is public, but the witness stays hidden.

## Random challenge

The reader asks a random question, which is called a challenge. Whoever makes a false claim cannot know it in advance, but may be lucky with the answer. So a chance of error remains. Independent repetition makes it smaller.

## Ordinary check

The comparison of names and headings is an ordinary check and not a zero-knowledge proof. The reader sees all the names.

# Chance

```rust
0.5
```

The chance says how likely it is, at most, that a false claim gets through one round. A round is one challenge with its answer. The number is an example. It means that a false claim gets through no more than half of the time.

# Repetition

```rust
chance * chance * chance
```

This is the chance, at most, that a false claim gets through three rounds. It has to get through all of them, so the chances are multiplied. With a chance of 0.5, the result is 0.125.

## Independent rounds

The multiplication is right only if the rounds are independent. Each challenge is chosen anew, and the earlier ones do not help anybody to guess it.
