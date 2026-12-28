A join puts all the open [proposals](/agents/proposal) that fit together into one temporary copy, and it accepts none of them.

# Etymology

*Join* came into English from French. The French word goes back to a Latin one that also means [*to yoke*](https://en.wiktionary.org/wiki/join). A yoke is a wooden bar that holds two animals together, so that they pull as one.

# Dictionary

In the dictionary, to join can mean to [combine into one](https://en.wiktionary.org/wiki/join). This is the sense chosen here: several proposals become one copy. The word can also stand for a [connection](https://www.merriam-webster.com/dictionary/join) between things.

A merge makes a connection, too, but it is a different step. With it, the [principal](/agents/principal), the person who decides, accepts a proposal. A join leaves this decision open.

# Usage

Other people use the word as well, and what they bring together is not always a proposal.

## Database

PostgreSQL is a program for databases, which keep data in tables. There a join forms [pairs of rows](https://www.postgresql.org/docs/current/tutorial-join.html), for example one row from each of two tables. Something is combined here, too, but it is data and not a proposed text.

## Thread

A thread is a part of a program that runs beside other parts. In the programming language Rust, to join a thread means to [wait](https://doc.rust-lang.org/std/thread/struct.JoinHandle.html) until it has finished. This is another meaning, because no common copy is made.

## Git

[Git](/git) is the program that records versions. Its command `git merge-tree` makes a [trial of a merge](https://git-scm.com/docs/git-merge-tree) and leaves the files as they are. A join here consists of such trials, one for each proposal that takes part.

# Proposal

A proposal is a [page](/web/page) about one word that waits for a yes or no. The example is a proposal for the folder [`agents/check`](/agents/check). A check is a row of questions that a computer answers about a proposal.

## Pull request

```rust
open && base == target
```

On the website GitHub, a proposal has the form of a pull request. This [statement](/language/statement) says whether it takes part in the join. The sign `&&` means “and”, and `==` means “is the same as”.

`open` is true as long as the pull request has been neither merged nor closed. A branch is a line of work with a name. `base` is the branch into which the proposal would be merged, and `target` is the branch for which the join is made.

## Head

The head is the newest [commit](/git/commit) of the proposal, and a commit is one recorded version. So the join takes the proposal for `agents/check` with its latest correction. If several proposals take part, one of them has to be the first.

# Order

```rust
if guide { 0 } else if root { 1 } else if folder { 2 } else { 3 }
```

This line gives each proposal a rank, and the lowest rank comes first. The questions are asked from left to right, and the first yes decides.

## Guide

The guide is the text of the folder [`agents`](/agents), which says how the other texts are written. A proposal that changes it has the rank 0.

## Root

The root is the top folder of the [repository](/git/repository), the place where Git keeps the files and their versions. Its text is the front page. A proposal for the front page has the rank 1.

## Folder

Every other folder with a text stands for a word. A proposal for such a word has the rank 2, and whatever is left has the rank 3.

## Tie

Two proposals can have the same rank. Then the number of the pull request decides, in ascending order, so the smaller number comes first. Each proposal after that has to fit what is already there.

# Trial

In a trial, Git finds out whether the next proposal fits. The command `git merge-tree` needs two sides for this.

## Previous tree

A tree is Git's list of what is in a folder. The previous tree is one side of the trial, and it contains what has been put together so far.

## Head

The other side is the head of the proposal. Git tries to make one new tree from the two.

## Status

```rust
status == 0
```

The status is the number with which the command ends. Zero means success, so the line is true if the proposal fits. One means a conflict. Any other number means an error.

## Temporary commit

After a success, the new tree is put into a temporary commit. The parents of a commit are the commits from which it comes. Here they are the result so far and the head of the proposal. The next trial starts from this commit. A conflict has no such result.

# Conflict

In a conflict, the two sides have different edits in the same place. For example, two proposals for `agents/check` change the first sentence of the text in different ways. Git cannot know which edit is wanted.

## Skip

The join skips the proposal that does not fit. What has been put together before it is retained.

## Next proposal

After that, the join goes on with the next proposal. So a single conflict does not keep the others out of the copy.

## Report

The join reports the conflict, so that the missing proposal does not go unnoticed.

## Path

The path says in which file the two sides disagree. In the example, it leads to the text in the folder `agents/check`.

## Error

An error is not a conflict, and no proposal is skipped because of it. The join stops, and the copy stays unchanged.

# Failure

```rust
status != 0 && status != 1
```

The sign `!=` means “is not the same as”. The line is true if the status means neither success nor a conflict. Then the trial has given no answer, and nobody knows whether the proposal fits.

## Stop

Because of the error, the join stops at this point. It does not try the remaining proposals.

## Previous copy

The copy from an earlier join is still there. A reader can go on using it, although newer proposals may be missing. Only a join that reaches its end can put another copy in its place.

# Change

```rust
!preview && tree != saved_tree
```

At the end of the join, there is one last tree. This line says whether it is saved as a new copy. The sign `!` before a word means “not”.

## Tree

`tree` stands for the last tree. Trees are compared by their content, so two trees with the same content count as the same.

## Saved tree

`saved_tree` is the tree of the copy that was saved before. If the two are the same, there is nothing new to save. If there is no saved tree yet, the new one counts as different.

## Preview

`preview` is true if somebody only wants to see what the join would give. Then nothing is saved, even if the tree is new.

## Branch

A new copy is saved on the branch `next`. There it can be opened like any other version.

# Copy

The copy shows the proposals as if they had all been accepted, except for those that were skipped.

## Reader

The copy is made for a [reader](/language/reader), who can be a person or an agent. They see the proposals side by side. So they can also notice two texts that contradict each other in different files, where Git finds no conflict.

## Trigger

A trigger is an event that starts a new join. One trigger is a [push](/git/push), with which new commits arrive. Another is the closure of a proposal. It is then no longer open, so the new copy does not contain it.

## Temporary

The copy is temporary. It is valid only until a later join replaces it, so nobody should rely on it as a lasting version.

## Accepted tree

The accepted tree is on the branch `public`. The join does not change it, and what is only in the copy has not been accepted.

## Approval

The copy contains no approval. That a proposal is in it says only that Git could put it together with the others. Whether its text is wanted is a separate question.

# Decision

A join prepares a decision but does not make it.

## Principal

The principal decides about each proposal. The copy helps them to see what it would look like beside the others.

## Merge

The principal accepts a proposal with the merge. In the example, the new text about the check becomes valid only then, even if it has long been in the copy.
