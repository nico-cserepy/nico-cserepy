Git is a program that records the versions of a folder, so that an [agent](/agents) can still read the older ones.

# Etymology

The program has its name from a [British insult](https://en.wikipedia.org/wiki/Git). What the insult says is in the dictionary.

# Dictionary

In the dictionary, a git is a [foolish person](https://www.merriam-webster.com/dictionary/git), and the word is an [insult](https://en.wiktionary.org/wiki/git). This sense is not meant here. With a capital letter, Git is the program, and this is the sense chosen here.

*GitHub* is not another name for the program. It is a host, which is a website where people keep their [repositories](/git/repository). A repository is a folder whose versions Git records.

# Usage

Other people mean the same program by the word, but they do not all need it for the same thing.

## GitHub

GitHub explains Git to its users because the [repositories](https://docs.github.com/en/get-started/using-git/about-git) on the website are made with it.

## GitLab

GitLab is a website for repositories, too. It describes Git as a program for [version control](https://docs.gitlab.com/topics/git), which is another expression for the recording of versions.

## Cargo

Cargo is a program that builds software in the programming language Rust. A dependency is a piece of software that another one needs. Cargo can fetch it from a repository and take [one exact commit](https://doc.rust-lang.org/cargo/reference/specifying-dependencies.html). A [commit](/git/commit) is a single recorded version.

# Versions

The example is this dictionary, in which each folder explains one word. An agent changes a text there for its [principal](/agents/principal). Then it records the new version of the folder as a commit.

## Commit

A commit contains the whole tree, which means all the folders and files, and not only the changed text. It also names an author. Git does not check this name, so it is no proof of who made the change.

## Unchanged file

Most files are the same in the new commit as in the one before. Such a file is the same blob in both, and a blob is the form in which Git stores a content. It also has the same [hash](/git/hash), a number calculated from the content. So Git does not need a second blob for it.

## Repository

The repository holds [the commits, the trees and the blobs](https://git-scm.com/docs/gitdatamodel) together. The older versions are there as well, so an agent can look up what a text said before a change.

## Several agents

Often more than one agent works on the same repository. Each of them makes a separate [proposal](/agents/proposal), which is a change that the principal can accept or refuse.

# Two agents

One agent proposes a new text about the word [license](/git/license), and another agent proposes one about the word *hash*. Each works in a separate copy of the folder, so neither overwrites the files of the other.

## Branch

Each agent records its commits on a branch. A branch is a name for the newest commit in a line of work, and this commit is called the tip. With every new commit the tip moves, and the name moves with it. In the end, however, both texts belong in the same dictionary.

# Merge

A merge brings two branches together. It is usually a commit with two parents. A parent is a commit that comes directly before, and here there is one on each branch.

## Separate folders

The texts about *license* and *hash* lie in separate folders. So Git can take both changes, and nobody has to choose between them.

## Conflict

It is different if both agents change the first sentence of the same text. Then there are two different edits in the same line, and this is a conflict. Git cannot know which edit is wanted, so the principal decides.

## Proposal

Even without a conflict, the principal reads the proposal first. In this dictionary, the merge is also the [publication](/web/publication), which makes the text open to everybody. Afterwards it would be too late for the reading.

## Fast-forward

Sometimes one branch has no new commits of its own. Then Git only moves its name forward to the tip of the other branch. This is called a fast-forward, and it adds no commit to the history.

# History

The history of a commit is the path from the commit to its parent, from there to the next parent, and so on. The commits hang together like the links of a chain.

## Parents

An ordinary commit has one parent and contains the hash of this parent. A merge commit has two or more parents. The root is a commit without a parent, so the path ends there.

## Graph

A graph consists of points and the lines between them. The history is a graph, because it is not always a single chain. It branches where two agents begin with the same commit. It can also have more than one root.

## Rewrite

In a rewrite, an old commit is replaced by a changed one, which has a new hash. Its descendants are the commits whose path leads back to it. They get new hashes, too, because each contains the hash of its parent.

A sibling is a commit with the same parent. It stays unchanged, even if it was made later. Another branch also stays unchanged if its path does not lead through the replaced commit.

## Witness

Somebody who has recorded the hash of a tip can compare it later. If the hash is the same, it is the same version. A different tip is no proof of a rewrite, because an ordinary commit changes the tip as well. But after a rewrite, the branch may no longer lead to the recorded commit.

# Lost version

A commit is unreachable if no name leads to it any more. It is not gone at once, and Git can [still find the retained object](https://git-scm.com/docs/git-fsck). But Git may delete it at some time.

## Deleted branch

The same can happen when a branch is deleted. If the branch with the text about *hash* is deleted before the merge, perhaps no other name leads to its commits.

## Reflog

The reflog is a list in which Git notes the earlier tips. An agent can find the hash of the lost commit there and rescue the commit, as long as Git has not deleted it.

## Tag

A tag is a name, too, but it stays where it is when an ordinary commit is added. So it can hold on to a version that is still needed. It is not completely fixed, because somebody can [replace the tag](https://git-scm.com/docs/git-tag).

## Unrecorded edit

None of this helps with an edit that was never recorded. An edit is unstaged if nobody has yet marked it for the next commit. If the file is then overwritten, Git has nothing from which it could bring the edit back. What has been recorded, however, can also lie in a second copy.

# Clone

A clone is a full copy of a repository, with the history of its branches.

## Backup

A clone can serve as a backup. If the first repository is lost, it can be restored from the clone.

## Shallow clone

A shallow clone has only a limited history, so older versions can be missing. As a backup, it is not enough.

## Exchange

After the copying, new commits are made on both sides. A fetch brings the clone the objects that it is missing, and objects are the pieces that Git stores. In the other direction, a [push](/git/push) sends commits from the clone to the other repository.

## Offline

Without a connection, a [bundle](https://git-scm.com/docs/git-bundle) can take the place of the other repository. It is a single file with commits and everything that belongs to them. If it is self-contained, it needs nothing from outside, and a clone can be made from it. The [registry](/git/registry), a store on the web for files, holds such a bundle.

One thing is not copied into a clone, and that is a hook.

# Hook

A hook is a program that Git starts by itself at a certain moment. The [pre-commit hook](https://git-scm.com/docs/githooks) runs before a commit is recorded. It is optional, so Git also works without it.

## Example

An agent has changed the text about the word *registry*, and the heading for the name `tag` is missing. The hook starts the [check](/agents/check), a row of questions that a computer answers.

The check compares the names at the top of the folder with the headings. It excludes only a name that has a text of its own, and `tag` has none.

## Refusal

The hook refuses the commit until the heading is there. But an agent can bypass the hook. So the commit alone does not show that the check has said yes.

## Installation

A hook is installed locally, which means in one copy only. Each further copy needs its own installation. So whoever clones a repository does not get the hooks of somebody else with it.

# Stranger

A stranger is somebody whose files the agent has no reason to trust. Their repository does not always come as a clone.

## Archive

An archive is a single file into which a folder has been packed. If the folder is a whole repository, the settings and the hooks of the stranger are in it, too. Then a Git command in the unpacked folder could start a program that the stranger has chosen.

## Local clone

So the agent does not work in the unpacked folder. It first makes a clone of it on its own computer, [with the option `--no-local`](https://git-scm.com/docs/gitsecurityboundary). Then Git does not simply copy the stored files but fetches the objects as if from another computer. The hooks and the settings stay behind.

## Untrusted code

The clone still contains the stranger's own files, and there can be programs among them. This code is untrusted, so the agent may read it but does not run it.
