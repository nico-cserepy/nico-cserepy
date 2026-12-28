A repository is a collection of files whose versions [Git](/git) records together.

# Dictionary

In the dictionary, a repository can be a [store for files](https://en.wiktionary.org/wiki/repository). This is the sense chosen here, and the store is kept by Git, a program that records versions. The word can also mean a [container](https://www.merriam-webster.com/dictionary/repository) in which things are kept. This sense is not meant.

The word with the nearest sense is *project*. A project is a [plan](https://www.merriam-webster.com/dictionary/project), so it is something that people want to do. The repository holds the files that belong to it.

# Etymology

*Repository* goes back to a [Latin word for a store](https://en.wiktionary.org/wiki/repository).

# Usage

Other people use the word as well, and not all of them mean files that Git records.

## Git

The root is the top folder of a repository. With the command [`git ls-tree`](https://git-scm.com/docs/git-ls-tree), Git lists what a recorded folder contains, for example the root. This is the meaning here, too.

## Registry

A [registry](/git/registry) is a store on the web from which others fetch files. Docker Hub is a registry for images, and an image is a program packed together with what it needs. There a repository is a [collection of images](https://docs.docker.com/docker-hub/repos).

## University

A university can keep its papers in a repository. The OAI has a [protocol](/web/protocol), a set of rules for messages, with which a program can [ask such a repository](https://www.openarchives.org/OAI/openarchivesprotocol.html) for descriptions of the papers. This repository is a service on the web and need not have anything to do with Git.

# Example

The example is this dictionary, which lies in a repository. Each word has a folder, and the names in the folder explain the word. The folder `agents/check`, for instance, belongs to the word [check](/agents/check), which is a row of questions that a computer answers about a proposed change.

# Entrance

The entrance is what somebody sees first when they open the repository. It consists of the files and folders that are there now.

## Root

At the root, a visitor sees only [names](/language/name), such as `agents`, `git` and `web`. So each name has to suggest by itself what lies in the folder.

## Guide

The guide is a text at the root. It gives the purpose of the repository and says in which order to read the rest. In this dictionary, it is the `AGENTS.md` in the top folder.

## History

A commit is one recorded version of the whole repository, and the history is made of all the commits so far. A commit can remove a file. The deleted file is then no longer at the entrance, but it is still in the history. So if a file is absent, the history can show whether it was deleted.

# Stranger

A stranger is a [reader](/language/reader) who does not know the repository yet. Here it is a fresh [agent](/agents), a program that does something for somebody and has seen nothing of the earlier work. Its answers show whether the entrance can be understood without help.

## Purpose

The stranger sees only the root and says what the repository is for. If the answer is wrong, the root does not show the purpose clearly enough.

## Wrong folder

The stranger gets only the names at the root and says in which folder it would look for a certain word. If it chooses the wrong folder, the names are misleading, and a folder is renamed.

## Proposed name

Before a new name is added, it is shown to a stranger as a proposed name. So a misleading name is noticed before it is in the repository.

# Score

```rust
(said - contradicted) / meant
```

This [statement](/language/statement) says how well a reader has understood the repository. The reader looks at it and then says what it means. This is compared with what it was supposed to mean.

## Meant

The [principal](/agents/principal) is the person who decides about the repository. They write down what a reader should understand, as a list of claims. One claim could be that each word has a folder. `meant` is the number of these claims. It has to be positive, because nobody can divide by zero.

## Said

`said` is the number of claims that the reader's answer matches. The answer need not use the same words, as long as it says the same thing.

## Contradicted

`contradicted` is the number of claims of which the reader says the opposite, for example that several words share one folder. A claim that the reader leaves out only adds nothing, but an opposite takes something away. So a mistake costs more than silence.

## Result

If the answer matches every claim and contradicts none, the result is 1. If it contains more opposites than matches, the result is below zero.

## Several readers

One reader can misunderstand something by chance. So several readers look at the same repository, and their scores are compared. If all of them are low, the cause is probably the repository and not the reader.

# Contract

The contract is the agreement that everybody who works in the repository keeps to. It is the whole tree, which means all the folders and files of the accepted version, and not only the guide.

## Checkout

A checkout is one version of the repository, laid out as ordinary files on a computer. A plain checkout is enough for reading the contract. Nobody needs a plugin for it, which is an addition to a program.

## Draft

A checkout can also contain a draft, which has not been accepted yet. A comparison with the accepted version shows where the two differ. What is only in the draft is not part of the contract.

## Link

The guide at the root has a link to the dictionary. There an agent can look up what the words in the contract mean.

# Repair

In a repair, an agent compares the repository with the accepted contract and suggests how to correct a difference.

## Missing license

A [license](/git/license) is a permission that says what others may do with a work. If the contract names a license but the repository does not contain it, the agent makes a proposal, which is a change that waits for the principal's decision.

## Unspecified license

If the contract does not say which license is meant, the agent changes nothing. Otherwise it would have to guess, and the choice is the principal's.

## Merge

A merge takes the proposal into the accepted version. This step is the principal's. Until then, the repair is only a suggestion.

# Readers

Access to a repository is shared: whoever may read it can read all its folders. So a single folder cannot be hidden from some of the readers.

## Different audience

An audience is the group of people for whom something is meant. Files for a different audience need a separate repository. For example, drafts that only the principal and the agents should see do not lie in the same repository as the published texts.

## Different rules

Files to which different rules apply also need a separate repository. Then everybody who opens one of the repositories finds only the rules that apply there.

# Creation

A new repository is created by the principal. An agent does not create one.

## Missing repository

If an agent needs a repository that does not exist, it sends the principal a request. It does not make a repository of its own in the meantime.
