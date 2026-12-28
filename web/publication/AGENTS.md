A publication is a step that opens something to every [reader](/language/reader), and each of them can keep a copy.

# Etymology

*Publication* goes back to the Latin [*publicatio*](https://en.wiktionary.org/wiki/publication). It is related to *public*, the word for what is open to everybody.

# Dictionary

In the dictionary, a publication can be the [act of publishing](https://en.wiktionary.org/wiki/publication). This is the sense chosen here. A publication can also be a [book](https://dictionary.cambridge.org/dictionary/english/publication) that has been published, which is not meant.

The word with the nearest sense is *distribution*. A distribution passes on copies, and such a copy can also be private. With a publication, every reader can get one.

# Usage

Other people use the word as well, and not all of them mean a step.

## Copyright

In the copyright law of the United States, a publication is the [distribution of copies](https://www.law.cornell.edu/uscode/text/17/101) to the public. This is a step, too, but there the copies decide. Here it is enough that everybody can read the thing.

## EPUB

EPUB is a format for digital books. There a publication is the [document](https://www.w3.org/TR/epub-33) itself, so the word stands for the thing and not for the step.

## PostgreSQL

PostgreSQL is a program for databases, which are ordered collections of data. There a publication is a [set of changes](https://www.postgresql.org/docs/current/logical-replication-publication.html) in a database. Here it is neither a document nor a set of changes, but a step that somebody has to take.

# Proposal

The example is the folder `game/interrupt`. An [interrupt](/game/interrupt) is an action in a [fight](/game/fight) that stops an [enemy's](/game/enemy) [spell](/game/spell). An [agent](/agents) offers the text about this word in a [proposal](/agents/proposal), and its [principal](/agents/principal) reads it and decides.

## Private repository

A [repository](/git/repository) is a collection of files whose versions [Git](/git) records. The proposal is a pull request in a private repository, which is not open to everybody. There the text is still a draft.

## Public repository

The public repository is open to everybody. It contains the accepted text and the whole history, which is all the versions recorded so far.

## Effect

A publication is irreversible, which means that nobody can undo it. So it is an [effect](/agents/effect), a step that needs the principal's yes. Before this yes, there has to be a search for what must stay private.

# Leak

A leak happens when something private gets out, for example a telephone number or a password.

## Search

The principal searches the text for such things. They also search the commit messages. A [commit](/git/commit) is one recorded version, and its message is the note that is recorded with it. The message becomes public together with the version.

## Password

If a password has got out all the same, it is replaced. The new one takes its place, so that the old one no longer opens anything.

## Before the merge

In a public repository, a leak can happen even before anything is accepted. The proposal is already open to everybody there, and so is every comment on it.

## Change of visibility

The visibility says who can see a repository. If a private repository is made public later, the drafts that it has retained become visible, too. So the drafts need as much care as the accepted text.

# Merge

The merge takes the text into the accepted version. The principal reads the whole text first and then merges it.

## Approval

If the proposal says that the merge will publish the text, the merge is also the approval of this publication. GitHub, a website for repositories, has [several ways to merge](https://docs.github.com/en/pull-requests/reference/pull-request-merges). They differ in what happens to the drafts.

## History

An ordinary merge makes a commit with two parents, which are the commits directly before it. One of them leads to the draft commits. So the history retains the whole branch, the line of work in which the text was written.

After the publication, a reader can see all these outgoing commits and not only the finished text. So the principal inspects them before the merge. A retained draft can be a reason to refuse it.

## Squash

In a squash, a single commit takes the place of all the draft commits, so the drafts do not go along. This commit needs a review, and so does its message. Then the text is accepted, but it still has to get to the public repository.

# Push

The push sends the accepted version to the public repository. The text is published only when the push has been successful.

## Attempt

After the merge, the push starts automatically. This is only an attempt, and it can fail. Then the public repository stays as it was.

## Delay

A successful push can also come late. No deadline says when the text has to be there, so the merge alone does not show whether it has arrived.

## Same hash

A comparison shows it. A [hash](/git/hash) is a number calculated from a content. If the file has the same hash in both repositories, its bytes, the small units that it is made of, are unchanged. For this comparison, somebody has to find the file in the public repository.

# Address

On GitHub, the address of the example has the form `https://github.com/<account>/<repository>/blob/<version>/game/interrupt/AGENTS.md`. The [account](/web/account) is the place on the website to which the repository belongs. The word `blob` stands for the content of a file, and at the end comes the path. The version can be given in two ways.

## Branch

The address can contain a branch, which always stands for its newest commit. Somebody who saves it as a bookmark finds a different text on the [page](/web/page) after a change. This is useful for whoever wants the newest version.

## Commit hash

The address can also contain the hash of a commit. Such a [link](/web/link) is [permanent](https://docs.github.com/en/repositories/working-with-files/using-files/getting-permanent-links-to-files): it leads to this one version, even if the text has changed since then.

# Reader

Whoever opens the address can read the text and keep a copy of it. Nobody can recall this copy.

## Unknown copies

It is also unknown who has a copy and how many there are.

## Other forms

The same is true of a post, a website and a package, which is a program or a part of one that others can fetch and install. When one of them has been published, its readers can keep copies, too.

## Deletion

A deletion removes the text only from the current version. The history of the repository retains it, and the copies of the readers are still there.

## Reuse

A reader may want to use the text in a work of their own. For this, it is not enough to have a copy. They also need a permission.

# License

A [license](/git/license) is such a permission, and it is given in advance. It says what others may do with a work.

## No license

If there is no license, everybody can still read the published text. The [terms of GitHub](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service) also allow a fork, which is a copy of the repository on the same website.

## Legal exception

The law can allow a reuse even without a license. This is an exception, so it does not cover every use.

## CC0 1.0

The texts of this dictionary are under CC0 1.0, so a reader need not look for an exception. CC0 is a waiver: the owners give up [their own rights](https://creativecommons.org/publicdomain/zero/1.0/legalcode.en) to a work, as far as the law allows.

## Foreign work

A foreign work belongs to somebody else, so the waiver does not cover it. The text contains only a link to such a work and no copy.

## Program

A program can have a different license from the texts. One option is [MIT-0](https://spdx.org/licenses/MIT-0.html).
