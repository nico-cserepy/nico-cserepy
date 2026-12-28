A registry is a store on the web from which others fetch a file by its [hash](/git/hash), a number that is calculated from the content.

# Dictionary

In the dictionary, a registry can be a [record](https://en.wiktionary.org/wiki/registry) or an [office](https://www.merriam-webster.com/dictionary/registry). Neither is meant here, because this registry is a store for files.

The word with the nearest sense is *repository*. A repository is one collection of files, and a registry can hold many repositories.

# Etymology

*Registry* goes back to the Middle English [*regestery*](https://en.wiktionary.org/wiki/registry), which possibly meant a record.

# Usage

Other people use the word as well, and not all of them mean a store on the web.

## Docker

Docker is a program that works with images. An image is a program packed together with what it needs. Docker can [fetch an image from a registry](https://docs.docker.com/reference/cli/docker/image/pull).

## npm

npm is a program that installs packages. A package is a program or a part of one, and npm gets it [from a registry](https://docs.npmjs.com/cli/v11/using-npm/registry).

## Windows

In Windows, the registry is a [database for settings](https://learn.microsoft.com/en-us/windows/win32/sysinfo/registry). It lies on the computer itself, so something else is meant by the word.

# Store

The example is this dictionary. It lies in a repository of [Git](/git), a program that records versions, and its hashes are calculated with the rule SHA-256. The registry holds a public copy of it outside Git.

## Agent

An [agent](/agents) needs an entry, which is the text about one word. If it knows the hash of the blob, it can fetch this one entry from the store.

## Proposal

The proposal for the store is a registry that follows the [rules of the OCI](https://github.com/opencontainers/distribution-spec/blob/v1.1.1/spec.md). The OCI is a group that writes common rules for registries, so that different programs can use the same store.

# Blob

A [blob](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects) is the object in which Git keeps the content of a file.

## Rule of this dictionary

In the registry, a blob consists of the same bytes from which Git calculates the hash. First comes Git's short header and then the content, and both are uncompressed. With SHA-256, the same bytes always give the same digits. So the hash in Git also fits the blob in the registry.

## Digest

In the registry, the hash is called a digest. Before the digits stand the algorithm, which is the rule of calculation, and a colon.

# Request

A request is a message in which the agent asks the registry for something. To fetch a blob, it sends a GET, the usual request for reading on the web. The request contains the address of the registry, the [name](/language/name) of the repository and the digest of the blob.

## Entry

If the agent asks for the blob of an entry, the reply contains the text of the entry, with Git's header before it.

## Read access

Read access is the permission to fetch something. The agent needs no more than this, because the request changes nothing in the store.

# Check

```rust
calculated == expected
```

This [statement](/language/statement) says whether the agent has received the right file. `calculated` is the hash that the agent calculates with SHA-256 from the received bytes. `expected` is the hash that a trusted Git repository gives for the file. The sign `==` means “is the same as”. If the answer is no, the agent does not use the file.

The OCI also advises comparing the content with its [digest](https://github.com/opencontainers/image-spec/blob/v1.1.1/descriptor.md) if the source is not trusted.

## Trusted commit

A commit is one recorded version of the whole repository. The [principal](/agents/principal) decides which commit is trusted, and the expected hash comes from there. It does not come from the registry, because then the store would only confirm itself.

# Manifest

A [manifest](https://github.com/opencontainers/image-spec/blob/v1.1.1/manifest.md) is a list of the blobs that belong together, with the digest of each one. It also has a digest of its own, so a single digest stands for the whole list.

## Files

In this dictionary, the manifest contains the blob digests of all the current files and the digest of the bundle. Two identical files have the same digest, but each keeps its own path in the list.

## Annotation

An annotation is a note in the manifest. The OCI leaves annotations optional, but this dictionary has a rule for them. One gives the path of each file, and another gives the hash of the commit. So the manifest is also a table in which the agent looks up a path and finds the digest.

# Tag

A tag in the registry is a label for a manifest. In this dictionary, the tag `latest` moves: after an update, it stands for the newest manifest. So the same tag can lead to different files at different times, but a digest always stands for the same content.

## Git tag

A tag in Git is a label, too, and usually stands for a commit. An ordinary new commit does not move it. But somebody can [replace the tag](https://git-scm.com/docs/git-tag), so it is no proof that the content is still the same.

# Bundle

A [bundle](https://git-scm.com/docs/git-bundle) is a single file that contains a repository with its history. Here it holds the whole dictionary with its public history.

The bundle is self-contained, which means that it needs nothing from outside. So an agent can make a clone from it, which is a full copy of the repository.

# Publication

[Publication](/web/publication) makes something open to everybody. Only what already lies in the public repository goes into the registry. So a draft from a private repository does not belong there.

## Deletion

A deletion removes a file from the store. It does not reach a copy that somebody has retained.

# Update

An update brings the registry to the newest version. It comes after the publication in the public repository. First, the new blobs are sent. The bundle is a single file, so it is sent whole each time. The manifest comes last, so it never lists a blob that is not there yet.

## Old copy

An agent has a copy and wants to know whether it is old. The tip is the newest commit of a branch, which is a line of work. The agent gives the name of the branch, and [`git ls-remote`](https://git-scm.com/docs/git-ls-remote) shows the tip. A different tip shows that the versions differ, but not which one is newer.

## Ancestor

The commit history in a local copy shows which version is newer, if it contains both commits. An ancestor is a commit that comes earlier in this history. With [`git merge-base`](https://git-scm.com/docs/git-merge-base) the agent can test whether one commit is an ancestor of the other.

## Result

If the commit of the copy is an ancestor of the tip, the copy is old. If the tip is an ancestor of that commit, the copy is ahead. If neither is true, there is a divergence: each side has commits that the other does not have.

# Missing file

A file can be missing from the manifest or from a clone. Each case has its own test.

## Manifest

The current tree is the list of files and folders in the newest commit. [`git ls-tree`](https://git-scm.com/docs/git-ls-tree) shows it, and in its recursive form it also shows the files in the inner folders. If a path is in the tree but not in the manifest, the file is missing there.

## Clone

In a clone, [`git fsck`](https://git-scm.com/docs/git-fsck) checks the objects and reports those that are missing.
