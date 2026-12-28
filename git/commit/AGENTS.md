A commit is one recorded version of a whole folder, which [Git](/git) keeps together with an author, a time and a reason.

# Dictionary

In the dictionary, a commit is something that is [recorded in a store of versions](https://en.wiktionary.org/wiki/commit). This sense is chosen here. It can also be the [end of a transaction](https://en.wiktionary.org/wiki/commit), a group of changes that count only together. As a verb, *commit* can mean [to pledge](https://www.merriam-webster.com/dictionary/commit). These two senses are not meant.

The word with the nearest sense is *change*. A change is an [alteration](https://www.merriam-webster.com/dictionary/change), so it is only what is different. A commit is the whole version, including everything that has stayed the same.

# Etymology

*Commit* goes back to a [Latin word](https://en.wiktionary.org/wiki/commit) that means *to send together*.

# Usage

Other people use the word as well, and not always for a version of a folder.

## Git

Git is a program that records versions. Its description says that a commit contains a [tree](https://git-scm.com/docs/gitdatamodel), which is the list of what is in the folder. This is the sense chosen here.

## GitHub

GitHub is a website for repositories, which are folders whose versions Git records. It can check the [signature of a commit](https://docs.github.com/en/authentication/managing-commit-signature-verification/about-commit-signature-verification). It means the same thing by the word.

## Database

PostgreSQL is a program for databases. There, `COMMIT` is a command that [completes a transaction](https://www.postgresql.org/docs/current/sql-commit.html). So something else is meant: an act and not a recorded version of a folder.

# Example

The example is a proposal for the folder [`agents/check`](/agents/check). A proposal is a pull request with the names and the text of a word. An [agent](/agents) records its first attempt as a commit, but a heading is missing in the text. The correction adds the heading, and the agent records it as a second commit.

# Record

A commit shows the whole folder as it was at one moment. The second commit in the example therefore contains all the names and the whole text, and not only the new heading.

## Author and time

The commit names an author and a time. So a reader sees who is said to have made the version, and when.

## Reason

The reason says why there is a new version. In the example, it is the missing heading.

## Parent

The parent is the commit that comes directly before. In the example, the first attempt is the parent of the correction. Only the first commit of a repository has no parent, because nothing was recorded before it.

# Version

```rust
tree != parent
```

This [statement](/language/statement) says whether the folder has changed since the commit before. `tree` is the [hash](/git/hash) of the top folder in this commit, a number calculated from its content. `parent` is the hash of the top folder in the parent, and not the hash of the parent itself. The sign `!=` means “is not the same as”.

In the example, the correction has changed the text. So the top folder has another hash, and the answer is yes.

## Same files

A commit can contain exactly the same files as its parent. Then the answer is no, but it is still a different commit. If the tree is the same, there is nothing new for others to read, so no [publication](/web/publication) follows.

## First commit

The first commit has no parent, so there is no comparison.

## Several parents

A commit that joins two lines of work has two parents. Then one of them is chosen, and the comparison is made with this one.

# Author

The author is whoever the commit names as its maker. An agent puts its own name there.

## Name

The name is no proof, because Git does not check it. Anybody can write any name there.

## Signature

A signature is a number that is calculated with a secret key. It shows that the holder of the key has signed the commit. This says more than the name alone.

## Correction

A correction is a new commit, and the earlier one stays as it was. Each attempt is a commit of its own, but all of them belong to one proposal. So the principal can see in one place how the text has changed.

# Review

In a review, somebody looks at a version and says whether it is right. The check, a row of questions that a computer answers, comes first. Its answer is about one exact commit. In the example, it says no to the first attempt, and this no is not about the correction.

## New commit

After a new commit, the review starts afresh. A yes to the earlier version does not count for the new one, even if only a heading has been added.

## Merge

The [principal](/agents/principal) reads the text and then merges the proposal, which means that they accept it. The merge is no endorsement of earlier proposals: it does not say that what they contained was right.

# Copy

Whoever passes on a text can also say which version it is. Then others get the same text, even if there is a newer one.

## Link

A [link](/web/link) that contains the hash of the commit leads to this one version. In the example, a link to the first attempt still shows the text without the heading.

## Registry

A [registry](/git/registry) is a store on the web from which others fetch a file by its hash. There the hash is called a digest, and it always stands for the same content. A tag is a label that can move to a newer version, so it does not say for certain which text somebody gets.
