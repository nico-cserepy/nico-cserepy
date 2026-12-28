An archive is a collection of records that are kept because nobody could make them again.

# Dictionary

In the dictionary, an archive is a [collection of records](https://en.wiktionary.org/wiki/archive) or [the preserved records themselves](https://www.merriam-webster.com/dictionary/archive). This is the sense chosen here. An archive can also be the [place where records are stored](https://www.merriam-webster.com/dictionary/archive). This sense is not meant.

Two other words have a similar sense. A *backup* is a copy of the current state. A *package* is a single file into which a folder is packed for transport. The text about [Git](/git) calls such a package an archive, too.

# Etymology

*Archive* goes back to a Greek word for the [office of a magistrate](https://en.wiktionary.org/wiki/archive), who was a high official.

# Usage

Other people use the word as well, and not all in the same sense.

## Web

The Wayback Machine is a collection of web pages from the past. It shows a page as it was on the [date of a visit](https://help.archive.org/help/using-the-wayback-machine). This is close to the sense chosen here.

## Mail

In a mail program, the archive is a folder for messages that are to be [out of the inbox](https://datatracker.ietf.org/doc/html/rfc6154) but not deleted. It can contain any message, even one that is easy to replace.

## Repository

A repository is where Git keeps a project with all its versions. On GitHub, a website for repositories, an archived repository is [read-only](https://docs.github.com/en/repositories/archiving-a-github-repository/archiving-repositories). People can still read it, but nobody can change it. There the word means a state and not a collection.

# Original

The example is a folder in which an [agent](/agents) has worked for its [principal](/agents/principal). Some of its files are irreplaceable, which means that nobody could make them again. These are the originals, and the archive keeps them. Other files are reproducible: they can be made again at any time, so the archive omits them.

## Test

The agent does not guess which files are reproducible. It tests this and tries to make the file again. If that fails, the file counts as an original.

## Raw log

A log is a list of what happened, written while it happened. It is raw as long as nobody has shortened or changed it. The same work cannot happen a second time, so the raw log is kept.

## Report

A report can be calculated from the log by a program. Whoever has the log and the program can make the report again. Such a report is excluded from the archive.

## Summary

A summary is shorter than the original, so something is always missing in it. It may stand beside the original but never overwrites it.

## Backup

A backup can be rebuilt from the current state, so it is not an original.

## Finished work

When the work is finished, its folder may still contain irreplaceable evidence. The raw log, for example, shows how a result came about. So the end of the work is no reason to delete the folder.

# Snapshot

A snapshot is a copy of a [page](/web/page) as it was at one visit. The page can change afterwards, so the snapshot is an original. With it stand the address of the source and the date of the visit.

## Raw copy

The raw copy is the page exactly as the visit found it. It lies outside the repository.

## Revision

If the page has changed by the next visit, the new snapshot is another revision. Each revision has its [hash](/git/hash), a number calculated from the content. With it, everybody can see whether two snapshots are the same.

## Missed visit

A missed visit leaves a gap in the archive. The next visit cannot close it, because it shows the page only as it is by then.

## Private access

Some pages can be read only by certain people. The archive leaves this access unchanged, so a private page does not become public through its snapshot.

# Log

```rust
new.starts_with(old)
```

A log grows, so it is archived again and again. `old` is the copy in the archive, and `new` is the log as it is now. This [statement](/language/statement) says whether the new log begins with the whole old one.

## Append

To append is to write something at the end. The bytes that were there before stay unchanged, so the answer is yes. The new log contains everything from the old one and can take its place.

## Mismatch

If the answer is no, something in the old part has been changed or removed. Then the agent keeps both logs, because each may contain something that the other lacks.

# Repository

A repository can be archived, too, but not everything that belongs to it lies in Git.

## Comments

On a website for repositories, people write comments in the issues, which are messages about the project. A clone is a copy of the repository with all its versions, but the comments are missing in it. So a clone alone is not a complete archive.

## Reference

A tree is a folder as Git stores it. The command `git gc` clears up a repository and can delete what nothing leads to any more. A reference, such as a tag, leads to the tree, so [Git keeps it](https://git-scm.com/docs/git-gc).

# Recovery

Recovery brings a record back from the archive. Only this shows whether the archive is of any use.

## Restore

The agent restores the file and compares its bytes with those of the original. If all of them are the same, the recovery has succeeded.

## Mismatch

If the bytes differ, the agent keeps the original. The restored file does not take its place.

## Index

An index is a list of what lies in the archive. It is insufficient as proof, because a file can stand in the list and still be damaged or missing.

# Loss

A loss is final when no copy is left.

## Last copy

Nobody can undo the deletion of the last copy, so it is an [effect](/agents/effect). The agent deletes this copy only with the approval of the principal.

## Doubt

Sometimes it is in doubt whether a file is an original or whether another copy exists. Then the agent keeps the file.
