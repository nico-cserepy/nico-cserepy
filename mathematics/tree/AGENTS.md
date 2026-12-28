A tree is a set of points joined by ties, in which all the points hang together and no path leads round in a circle.

# Etymology

*Tree* goes back to an Old English word that could also mean [*wood*](https://en.wiktionary.org/wiki/tree#Etymology_1). Not every sense of the word has kept the wood, but the branches have stayed.

# Dictionary

In the dictionary, a tree is first of all a [tall plant](https://dictionary.cambridge.org/dictionary/english/tree). This sense is not meant. In mathematics, a tree is a [connected graph without a cycle](https://en.wiktionary.org/wiki/tree#Noun), and this is the sense chosen here. *Connected* means that a path leads from each point to every other one. A cycle is a path that comes back to its start.

The word with the nearest sense is [*graph*](/mathematics/graph). A graph consists of [vertices and edges](https://en.wiktionary.org/wiki/graph#Noun), which are called points and ties here. Every tree is a graph, but a graph can also have a cycle or fall into separate pieces.

# Usage

Other people use the word as well, but their points are different things, and one of them means only a part of the tree.

## Mathematics

In graph theory, any two points of a tree are joined by [exactly one path](https://en.wikipedia.org/wiki/Tree_(graph_theory)). A second path between them would close a circle.

## Language

A program is a text with a [syntax](/language/syntax), the rules that say which of its parts belong together. An [abstract syntax tree](https://en.wikipedia.org/wiki/Abstract_syntax_tree) shows this. Its points are the parts of the program.

## Git

[Git](/git) is a program that records the versions of a folder. There, a tree is the [list of what lies in one folder](https://git-scm.com/docs/gitdatamodel). In the sense chosen here, such a list is only one point, and the tree is the folder with everything in it.

# Graph

To see a folder as a graph, one has to know what its points and its ties are.

## Object

The points are objects, which are the things that Git stores. Each folder is an object, and so is each file.

## Entry

The ties are the entries. An entry is one line in the list of a folder, and it joins the folder to a thing that lies directly in it.

## Direction

An entry has a direction: it leads from the folder to the thing in it and not back. Whoever follows the entries never returns to the start, so there is no cycle in this direction. This alone does not make a tree, because two entries could still lead to the same point.

# Root

The root is the point to which no entry leads. In a folder with everything in it, this is the folder at the top.

## One parent

Every other point has exactly one parent, the folder in which it lies. Going from parent to parent, one never has a choice and always arrives at the root.

## Leaf

A leaf is a point from which no tie leads any further. A file is a leaf, because nothing lies in it.

## Path

In this dictionary, the path of a word begins at the root. `game/interrupt` leads through the folder `game` to the word [interrupt](/game/interrupt), an action that stops the spell of an enemy. A path can have few steps or many, and they can be counted.

# Formula

Steps can be counted in every tree with a root, and a formula is a small one. In `a + b * c`, the plus is the root, and `a`, `b` and `c` are the leaves.

## Subformula

Below the plus stand `a` and `b * c`. The second is a subformula, a part that is a formula itself. The sign `*` multiplies, and this part is calculated before the plus.

## Depth

The depth is the number of ties on the longest path from the root to a leaf. A single letter has the depth 0, `b * c` has 1, and the whole formula has 2. So the depth of a formula is one more than that of its deepest subformula.

# Branch

What the subformula is in a formula, the branch is in every tree with a root: a point together with everything below it.

## Subtree

A branch is itself a tree and is therefore called a subtree. Its root is the point at which it begins, and its own branches are trees again. A rule that is applied in this way to each smaller part is called recursion. It ends at the leaves.

## Scope

In this dictionary, a branch is also a [scope](/language/scope), the area in which a word has one meaning. The meaning of `game/interrupt` belongs to the branch `game`. In another branch, the same word can mean something else.

## Rename

If the folder `interrupt` gets another [name](/language/name), everything in its branch stays as it was. What changes is its parent `game`, because the name stands in the list of the parent.

# Folder

This list is all that Git stores of a folder itself.

## Sorted entries

The entries are sorted by name. So it does not matter in which order the things came into the folder.

## Mode

Besides the name, each entry has a mode. It says what kind of thing the entry leads to, for example a file or another folder.

## Blob

A blob is the form in which Git stores the content of a file. It contains only the bytes, the small numbers of which the content consists. The name of the file is not in it.

## Subtree

An inner folder has a list of its own. The outer list does not repeat it but gives its [hash](/git/hash), a number that is calculated from the content. For a file, the entry gives the hash of the blob.

## Header

Before the content of each object, Git puts a [header](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects), which gives the type and the size. The hash is calculated from both together.

# Hash

Since each list contains the hashes of what lies in the folder, the hash of the root depends on the whole tree.

## Change

If a file changes, its hash changes, and so does the list in which this hash stands. The same happens to all the ancestors, which are the folders on the way up to the root. The branches beside this way keep their hashes.

## Same content

The format is the rule by which the hash is calculated. In the same format, the same content always has the same hash. In two different formats, the hashes differ, although the content is the same.

## Comparison

To compare two trees, it is enough to compare the hashes of their roots. This needs the full digest, which means all the digits of the hash. Two different hashes can begin with the same digits.

## Empty file

An empty file has a hash, too. All empty files have the same one, because their content is the same, namely none. So one hash can stand in many places of a tree.

# Copy

If two entries give the same hash, they lead to the same object, and Git needs to store it only once.

## Shared blob

A copied file is therefore no second blob. Both entries lead to the first one, even if the two files have different names.

## Shared subtree

A copied folder is a shared subtree in the same way: there are two paths but only one object. Seen by its paths, the whole folder is still a tree. As Git stores it, the shared object has two parents, so this graph is no tree in the sense chosen here.

The paths keep the two places apart. They do not say who made the copy, when or why.

# Commit

A [commit](/git/commit) is one recorded version of the whole folder, and it adds what the tree leaves out.

## Root tree

The commit contains the hash of the root. From there, the entries lead to every file of this version.

## Author

The commit names an author and a time.

## Message

The message is a text in the commit, and it is the place for the reason.

## Parent

The parent of a commit is the commit directly before it. A merge brings two lines of work together, so it has more than one parent. If both lines go back to the same earlier commit, two paths lead there. The folder in each version is a tree, but the history of the versions is then none.

# Agent

An [agent](/agents) that looks up a word here has to know which of the things in front of it counts.

## Original

The original is the tree that Git keeps. Everything else that shows the words is made from it.

## Definition

The definition of a word stands in a file in the folder of the word. So the agent follows the path to the folder and reads the definition there.

## Index

An index is a list that makes searching faster. It is not the original, so it may be lost or out of date. The agent can rebuild it from the tree at any time.
