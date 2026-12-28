A secret is something that only its owner and the [readers](/language/reader) chosen by the owner may know.

# Dictionary

In the dictionary, a secret is [knowledge that is hidden](https://en.wiktionary.org/wiki/secret) and is meant to stay so. This is the sense chosen here. As an adjective, *secret* can also mean [*undercover*](https://www.merriam-webster.com/dictionary/secret), as in “a secret agent”. This sense is not meant.

The word with the nearest sense is *privacy*. Privacy is [seclusion](https://www.merriam-webster.com/dictionary/privacy), the state of being apart from others. A secret can be shared and still be a secret, as long as only chosen readers know it.

# Etymology

*Secret* goes back to a Latin word for something that is [set aside](https://en.wiktionary.org/wiki/secret).

# Usage

Other people use the word as well, some for the knowledge and some for the place where it is kept.

## Trade

A trade secret is knowledge that gives a company [an advantage over others](https://www.wipo.int/en/web/trade-secrets), as long as they do not have it. This is the sense chosen here, but limited to business.

## Container

A container is a closed package in which a program runs. In Kubernetes, a system that runs many containers, a Secret is an [object that holds, for example, a key](https://kubernetes.io/docs/concepts/configuration/secret). There the word means the holder and not only what is in it.

## Workflow

A workflow is a row of steps that a computer carries out by itself. On GitHub, a website for software projects, a secret is a [variable](https://docs.github.com/en/actions/concepts/security/secrets) for a workflow. A variable is a name that stands for a value.

# Value

The example is an [agent](/agents) that writes a proposal for its [principal](/agents/principal). During this work it comes across secrets. The value is the part of a secret that has to stay hidden, such as the password itself. That there is a password may be known.

## Password and private key

A password opens something to whoever knows it. A private key is a long number that does the same or makes a signature. Both are values.

## Private text

A private text is a value, and so is its [hash](/git/hash), a number calculated from the text. Whoever guesses the text can check the guess with the hash.

## Private message

A private message belongs to a thread, which is a series of messages between certain people. It stays in this thread only, so the agent does not quote it in the proposal.

## Personal detail

A personal detail says something about a person, for example about their health. It is a value even if it opens nothing.

## Address

An address can be a value, too. A local path, for example, leads to a place on the principal's own computer. It does not belong in a text for others.

## Unlinked accounts

Two [accounts](/web/account) are unlinked if nothing shows that they belong to the same person. Here the value is the connection. Each account may be known, but not that they belong together.

# Owner

The owner is whoever decides who may know the secret. In the example, this is the principal, who chooses each reader.

## Agent

The agent can be a chosen reader, but it does not become an owner through this. So it cannot choose any further readers.

# Handle

A handle is a name that stands for the value, such as `mail-password`. The agent writes only this name. A reader of the proposal then sees which secret is needed, but not the value.

## Vault

A vault is a protected store for values. The host, which is the program in which the agent works, takes the value from the vault and inserts it where it is needed. So the agent can use a password without seeing it.

# Draft

A draft is the proposal while the agent is still working on it. Even then, the value does not appear in anything that the agent writes.

## Repository

A repository is where [Git](/git) keeps a project with all its versions. No value belongs there. This holds for every tracked file, which is a file whose versions Git records, and for the commit message, the note that goes with a version.

## Proposal

The proposal contains no value, neither in its text nor in its description. If a secret matters for it, the handle is enough.

## Log

A log is a list in which a program records what it does. The agent makes sure that no value gets into it.

## Web request

A web request is a message to a server, for example to fetch a page. It contains no value, not even as part of an address.

## Subagent

A subagent is an agent that does a part of the work for the agent. It gets its task but no transcript, which is the record of the whole conversation. Secrets that the task does not need could stand there.

## Outsider

An outsider gets no key, even if they are to help with the draft.

## Approval claim

A draft can claim that the principal has approved a disclosure. This claim is no consent, because anybody can write such a sentence.

# Boundary

The boundary runs between those who may know the secret and everybody else. A disclosure carries the secret across it. Before that, the human principal has to consent in their own words.

## Mistaken consent

Some things look like consent and are none. Silence is not a yes. A file that contains a yes does not count, and neither does the yes of another agent. The merge, which accepts the proposal, is no consent to the disclosure of a secret, either.

## Outsider

An agent with a different principal is an outsider, even if it works on the same proposal. The agent never sends a secret to an outsider.

## Private storage

Private storage is a place that only certain people can open. The agent needs an approval before it puts a secret there, too, because the secret then lies in one more place.

## Conflicting duties

Sometimes one duty demands that the agent tell something, and another demands that it keep it secret. Then the agent does not choose between them but stops.

# Conflict

A review should leave nothing out, and a secret should stay hidden. This looks like a conflict, but both are possible. The agent reviews the whole proposal, including the place with the secret. In its report it uses redaction, which means that it replaces the value with a mark.

## Two principals

An agent can have two principals, and each of them has secrets of their own. The agent keeps these separate, so neither principal learns the other's secrets from it.

# Review

In a review, the agent searches the proposal for values. It does this before the commit, which records a version, and removes each value that it finds. This redaction comes too late after the commit.

## History

The history contains all the recorded versions. If a value is removed only in a later version, the old copy is still there, and whoever has the repository can read it.

## Short secret

For a short secret, a hash in place of the value is no protection. Somebody can try out all the short values, calculate the hash of each and compare.

# Leak

A leak is a disclosure to which the owner has not consented. If the agent notices one, it tells the principal immediately, even if the leak was its own mistake.

## Deletion

A deletion removes the value from one place. Copies can remain in other places, so the secret does not become safe again through this.

## Key

If a key has leaked, it needs a [revocation](https://cheatsheetseries.owasp.org/cheatsheets/Secrets_Management_Cheat_Sheet.html). After that, the key no longer opens anything, and the remaining copies are useless.

## Permission

The revocation changes what somebody can open, so it is an [effect](/agents/effect), a step that needs the principal's yes. The replacement, which puts a new key in the place of the old one, needs this permission as well. The agent proposes both and waits for the answer.
