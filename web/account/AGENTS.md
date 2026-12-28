An account is a place with a [name](/language/name), on a website or a computer, where a holder keeps things and answers for what is done there.

# Dictionary

In the dictionary, an account can be what a [registered user](https://en.wiktionary.org/wiki/account) has, or an arrangement for the use of an [internet service](https://www.merriam-webster.com/dictionary/account). This is the sense chosen here. An account can also be [money at a bank](https://en.wiktionary.org/wiki/account), a [report](https://en.wiktionary.org/wiki/account) or an [explanation of one's conduct](https://www.merriam-webster.com/dictionary/account). These three senses are not meant.

The word with the nearest sense is *sign-in*. A sign-in, for example with a password, only opens the account.

# Etymology

*Account* goes back to the Latin [*computo*](https://en.wiktionary.org/wiki/account), a word for reckoning, which means calculating.

# Usage

Other people use the word as well, each for a purpose of their own.

## Mac

On a Mac, each user can have an account with [separate settings](https://support.apple.com/guide/mac-help/add-a-user-or-group-mchl3e281fc9/mac). Such an account is on a computer and not on a website.

## GitHub

GitHub is a website for repositories. It distinguishes the account of a [person from that of an organization](https://docs.github.com/en/get-started/learning-about-github/types-of-github-accounts).

## Registry

A [registry](/git/registry) is a store on the web, and GitHub has one for packages. A package there can have [granular permissions](https://docs.github.com/en/packages/learn-github-packages/about-permissions-for-github-packages), which are set for the package itself and not for its repository. This matters in a transfer.

# Holder

The example is an account on a website for repositories. A repository is where [Git](/git) keeps a project with all its versions. The [principal](/agents/principal) is the holder of the account and keeps repositories there. An [agent](/agents) works in the account for the principal.

## Answer

The holder has to answer for the account, and this includes [what an agent does in it](https://docs.github.com/en/site-policy/github-terms/github-terms-of-service). The holder also counts as the author of what appears there, so the responsibility is theirs.

## Organization

An organization can be a holder, too. It cannot sign in by itself, so its members do this.

# Address

```rust
address.split_once('/').map(|(account, _)| account) == Some(holder)
```

This line says whether a repository belongs to the expected account. `address` has the form `owner/repository`, and `holder` is the name that is expected. `split_once` cuts the address at the first slash, and `account` is the part before it. If this part is the same as the expected name, the answer is yes.

## Host

The host is the name of the website, such as `github.com`. It is removed from the address beforehand. Otherwise the line would take the host for the account.

## No slash

An address with no slash names no owner. Then there is nothing to compare, and the answer is no.

## Personal work

If a task is about the principal's personal work, the agent looks under the name of the principal's account first.

# Voice

What an account says is taken as the words of its holder. So a promise made by a company belongs in the account of the organization, and a personal opinion belongs in the account of the person.

## Wrong account

If the agent notices that it is in the wrong account, it stops. Otherwise a personal opinion could look like the opinion of the company.

# Loan

In a loan, the agent uses the account, but the account still belongs to the holder. The agent first verifies who the holder is. The permission to use the account covers only the task.

## Signed in

Sometimes the account is already signed in when the agent begins. This makes a step possible, but it is no approval.

## Approval

A message to an outsider is an [effect](/agents/effect), and so is the change of a permission. Each of them needs the principal's approval, even in an account that the agent may use. The agent also needs this approval before it opens a new account.

# Rehearsal

In a rehearsal, the agent tries out a task, and nothing that it writes has a recipient. A live login opens the real account, so it is forbidden here.

## Separate user

The rehearsal takes place under a separate user of the computer, with a login that is made only for tests. So the principal's private settings stay untouched.

# Transfer

A transfer gives a repository to another account. From then on, the repository has a new owner.

## Package

A package is a program or a part of one, stored where others can fetch and install it. If it has account scope, it belongs to the account and not to the repository. So it stays with the old owner when the repository moves.

## Publisher

The publisher is whoever makes the package available to others. The agent verifies who this is before the transfer.
