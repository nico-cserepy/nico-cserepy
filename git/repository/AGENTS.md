A repository is a folder whose versions [Git](/git) records.

# Etymology

*Repository* goes back to the Latin [*repositorium*](https://en.wiktionary.org/wiki/repositorium#Latin), which could mean a *cabinet*. Today the word need not stand for a piece of furniture.

# Dictionary

In the dictionary, a repository can be a [store for files](https://en.wiktionary.org/wiki/repository). This is the sense chosen here, and the first sentence narrows it down: Git records the versions of the files. A repository can also be a [container](https://www.merriam-webster.com/dictionary/repository) for things of any kind, which is not meant.

The word with the nearest sense is *project*. A project is a [plan](https://www.merriam-webster.com/dictionary/project), and a repository is the place where the files for it can lie.

# Usage

Other people keep different things in a repository.

## University

A university can keep its papers in a repository. For such stores there are [common rules](https://www.openarchives.org/OAI/openarchivesprotocol.html). This is a store, too, but the word says nothing there about versions that Git records.

## Registry

Docker Hub is a [registry](/git/registry), a store on the web from which others fetch files. A repository there [holds images](https://docs.docker.com/docker-hub/repos). An image is a program packed together with what it needs, so this is another meaning.

## Git

In Git, the word has the meaning chosen here. The topmost folder of a repository is called the root, and the command `git ls-tree` can [list what is in it](https://git-scm.com/docs/git-ls-tree).

# Example

The example is a repository that contains a dictionary, such as this one. Each word has a folder of its own, and an [agent](/agents) works on the texts for its [principal](/agents/principal).

One of the folders is `agents/check`. It explains the word [check](/agents/check), which is an inspection of a [proposal](/agents/proposal). A proposal is a text that the agent offers and that the principal can accept or refuse.

# Contract

The contract is what the principal has accepted and what the agents keep to. It is the whole tree, which means all the folders and files, and not only the text about one word.

## Checkout

A checkout is a copy of the files in which an agent works. A plain checkout is enough for reading the contract. No plugin is needed, which would be an addition to a program.

## Draft

A checkout can also contain a draft, which is a text that the principal has not accepted yet. A comparison with the accepted version shows where the two differ.

## Guide

The guide is a text in the root. It contains a [link](/web/link) to the dictionary, so an agent can look up there what a word in the contract means. The guide also belongs to what somebody finds first.

# Entrance

The entrance is what somebody finds when they open the repository. These are the files of the current version.

## Removed file

A [commit](/git/commit) is one recorded version. It can remove a file, and then the file is no longer at the entrance.

## History

The history consists of all the recorded versions, and a deleted file is still in it. So if a file is absent, the agent can look for it there. The history shows what was in the repository, but what the repository is for has to be said elsewhere.

## Purpose

The guide says what the purpose of the repository is. It also says in which order the files should be read.

## Names

The root also shows the [names](/language/name) of the top folders. In the example, one of them is `agents`, and the folder `check` lies inside it. How much these names say can be tried out with somebody who knows nothing else.

# Stranger

A stranger is somebody who does not know the repository yet. They see only the names in the root, and from these alone they say what its purpose is.

## Fresh agent

A fresh agent knows nothing of the earlier work, so it can be the stranger. In the example, it is asked where the word *check* is explained. If it chooses the wrong folder, the folder needs a better name and is renamed.

## New folder

Before a folder is added, its proposed name is tried out in the same way. The answer of a stranger can be right in one part and wrong in another.

# Score

```rust
(said - contradicted) / meant
```

This [statement](/language/statement) says how much of what the principal meant has reached a [reader](/language/reader), here the stranger. The sign `/` stands for a division.

## Meant

`meant` is the number of claims that the principal wants to convey. A claim is a single thing that somebody says, for example that each folder stands for one word. There has to be at least one claim, because nothing can be divided by zero.

## Said

`said` is the number of matches, which are the claims that also appear in the reader's answer.

## Contradicted

`contradicted` is the number of opposites, which are the claims that the reader turns into their contrary. Each of them takes away as much as one match adds.

## Result

If the reader has said every claim and contradicted none, the score is 1. The more is missing or contradicted, the lower it is.

## Several readers

Several readers can answer separately, and then their scores are compared. But a score only measures and corrects nothing.

# Repair

A repair is a change with which an agent corrects something in the repository, for example the name of a folder. It is compared with the accepted contract, so the principal can see what would be different.

## Missing license

A [license](/git/license) is a permission that says what others may do with a work. If the repository has none, the agent can offer one in a proposal. As long as it is not specified which license is wanted, the agent changes nothing.

## Merge

The merge is the step with which the principal accepts the repair. From then on, it belongs to the version that every reader finds.

# Readers

The readers of a repository share one access. Whoever may read it can read all the folders, and no single folder is kept from them.

## Different audience

If a text is meant for a different audience, it belongs in a separate repository.

## Different rules

The same is true if different rules apply to some of the readers. In both cases, the separate repository may not exist yet.

# Creation

A new repository is created by the principal. An agent does not create one, even if its work needs one.

## Request

If a repository is missing, the agent sends the principal a request. The principal then decides whether to create it.
