A binomen is a [name](/language/name) made of two parts, of which the first stands for a group and the second for one member of it.

# Etymology

*Binomen* goes back to [two Latin words](https://en.wiktionary.org/wiki/binomen). *Bis* means *twice*, and *nomen* means *name*. So the origin speaks of two names, but it does not say what they stand for.

# Dictionary

In the dictionary, a binomen is a [name with two parts](https://en.wiktionary.org/wiki/binomen), and in particular the [name of a species](https://dictionary.cambridge.org/dictionary/english/binomen), which is one kind of living thing. Here the sense is wider: the first part can name any group, and the second names a member of it. So the species is the typical case, but not the only one.

# Usage

## Zoology

Zoology is the study of animals. Its rules say that the name of a species is [a combination of two names](https://code.iczn.org/chapter-2-the-number-of-words-in-the-scientific-names-of-animals/article-5-principle-of-binominal-nomenclature).

## Botany

Botany, the study of plants, also gives a species two names: [the genus and an epithet](https://www.iapt-taxon.org/nomen/pages/main/art_23.html). The genus is the group, and the epithet is the word that is added for the species.

## GitHub

GitHub is a website for [repositories](/git/repository), which are folders whose versions [Git](/git) records. It names each of them by [its owner and its own name](https://docs.github.com/en/rest/repos/repos). This is an analogy and not a scientific name. How far it goes can be seen only when the parts of a scientific name are clear.

# Species

The example is *Gorilla gorilla*, the scientific name of the [western gorilla](https://en.wikipedia.org/wiki/Western_gorilla).

## Genus

The first word, *Gorilla*, is the genus, a group of related species. By itself, it does not say which species is meant.

## Specific name

The second word, *gorilla*, is the specific name. It says which member of the genus is meant. Only the two words together are the name of the species.

## Trinomen

A trinomen has three parts. It stands for a subspecies, which is a group within a species. So it is no longer a binomen, and for the comparison with GitHub the two parts are enough.

# Comparison

The genus corresponds to the [account](/web/account), which is the owner's place on the website. The species corresponds to the repository. As a species belongs to a genus, a repository belongs to an account.

## Specimen

A specimen is one single animal. It corresponds to a [commit](/git/commit), which is one recorded version of the repository. The two names do not say which animal or which version is meant.

## Family

A family is the group above the genus. It corresponds to the host, the website on which the accounts lie. The family is not part of the binomen, and the host is not part of the pair of names. But whoever wants to open the repository needs the host as well.

# Address

```text
github.com/owner/repository
```

An address on GitHub names the host, then the account and then the repository. `owner` and `repository` are placeholders, so the real names take their place.

## Slash

The slash between the two names separates the owner from the repository. Before it stands the group, and after it the member. So `owner/repository` is the part of the address that resembles a binomen.

## Reading order

The host is read from the right: first `com`, then `github`. The path, which is the part after the host, is read from the left: first the owner, then the repository. So the path has the same order as the name of a species.

## Owner

The owner in the address is the account. So the pair depends on this account, and the account depends on somebody else.

# Account

An account exists on a host, and the terms of GitHub allow the host to [suspend the access](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service). So the owner does not have sole control over the pair. The host also sets the limit within which the pair has its meaning.

# Scope

The [scope](/language/scope) of a name is the area in which it has one meaning. For the pair, this area is one host.

## One host

On one host, the pair is unique. No two repositories there have both the same owner and the same name.

## Other host

On another host, the same pair can stand for a different repository. It is then a homonym, a name that is spelled the same but means something else. Only the host shows which repository is meant.

## Rename

The pair can also change on the same host. After a rename, an old [link](/web/link) is [redirected to the repository](https://docs.github.com/en/repositories/creating-and-managing-repositories/renaming-a-repository) under its new name. As long as this works, the old name is a synonym, a second name for the same thing.

If a new repository gets the old name, the redirect ends. So the pair alone does not show whether somebody still has the same thing in front of them.

# Copy

On another computer, a copy of the repository can have a local name, which need not match the pair. A commit is recognized by its [hash](/git/hash), a number that is [calculated from the content](https://git-scm.com/book/en/v2/Git-Internals-Git-Objects). It stays the same in every copy, whatever the folder is called.

So the hash says which version it is, and the pair says where the repository lies. For this, the pair can even use the same word twice.

# Tautonym

A tautonym is a binomen in which both parts have [the same spelling](https://en.wikipedia.org/wiki/Tautonym). *Gorilla gorilla* is one. Only the initial capital distinguishes the genus from the specific name.

## Type species

The species has an old name, *Troglodytes gorilla*, in which the genus is a different word. A type species is the species to which [the name of a genus is tied](https://en.wikipedia.org/wiki/Type_species). For the genus *Gorilla*, it is [the species with this old name](https://en.wikipedia.org/wiki/Gorilla). So here the doubled name belongs to the species that stands for its genus.

## Placeholder

On GitHub, the same pattern is `owner/owner`: the repository has the same name as its account. Because the pair is unique, each account can have only one such repository. GitHub gives it a special place.

# Profile

The profile is the [page](/web/page) of an account. GitHub can show there [the README of the repository with the same name](https://docs.github.com/en/account-and-profile/how-tos/profile-customization/managing-your-profile-readme). A README is a text that introduces something.

## Public repository

The repository has to be public. The text has to lie in the root, which is the top folder, under the filename `README.md`, and it must not be empty. The ending `md` stands for Markdown, a simple way to mark headings and links in a text.

## Display

If the repository is new and belongs to a personal account, the README is displayed automatically. A managed user, whose account is administered by somebody else, is excluded from this. The README is only one file, and the repository has room for more.

# Word list

By convention, the public repository with the same name as the account also holds a dictionary. So whoever knows the account knows the address of the dictionary, too.

## Principal

The dictionary belongs to the [principal](/agents/principal), the person for whom an agent acts. It is an [etymontology](/language/etymontology), which means that it contains the words whose meaning the principal has accepted.

## Lookup

An [agent](/agents) looks up a word in this dictionary even when it works in another repository. So all the agents use the same meanings.
