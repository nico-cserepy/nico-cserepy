A proposal is a complete [page](/web/page) about one word that an [agent](/agents) offers to its [principal](/agents/principal), who answers with yes or no.

# Dictionary

In the dictionary, a proposal can be an offer, as [Merriam-Webster](https://www.merriam-webster.com/dictionary/proposal) and [Wiktionary](https://en.wiktionary.org/wiki/proposal) explain. This is the sense chosen here. A proposal can also be a [plan](https://en.wiktionary.org/wiki/proposal), which is not meant.

The word with the nearest sense is *suggestion*. A suggestion can be a mere [idea](https://www.merriam-webster.com/dictionary/suggestion), but a proposal here is a finished page. An order is something else, because it leaves no choice. So is a report, because it asks for no decision.

# Etymology

*Proposal* is made from the verb *propose* and the [suffix](https://en.wiktionary.org/wiki/proposal) *-al*. *Propose* goes back to a word for the [placement](https://en.wiktionary.org/wiki/propose) of a thing.

# Usage

Other people use the word as well, and not all of them offer a page about a word.

## Git

[Git](/git) is a program that records versions. On GitHub, a website for such versions, a change is proposed in a [pull request](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/proposing-changes-to-your-work-with-pull-requests/about-pull-requests). A proposal here has this form, too, but a pull request elsewhere can contain any change.

## Purchase

When a government makes a purchase, a proposal is the [bid of a seller](https://www.acquisition.gov/far/15.203). This is an offer, too, but it is about a purchase and not about a word.

## Python

[Python](/computer/python) is a programming language. There a proposal describes a [new feature](https://peps.python.org/pep-0001) of the language. It also waits for a decision, but it is not about the meaning of a word.

# Offer

The example is the folder `game/interrupt`. An [interrupt](/game/interrupt) is an action with which a [hero](/game/hero) stops the [spell](/game/spell) of an [enemy](/game/enemy). The agent offers the principal the page about this one word.

The page is complete, so the principal sees everything that a yes would accept. They need to answer only yes or no. A private detail does not belong in the offer.

# Pull request

```rust
description == text(files)
```

A pull request shows the proposal on GitHub. Its title is the path of the folder, here `game/interrupt`, and its description contains the whole text. The line says whether this description is equal to the text in the files. If it is true, the principal reads exactly the text that the merge would accept.

## Diff

The diff shows what the proposal changes, and it leaves nothing out. An old paragraph is red and a new one is green. If the paragraph about the enemy's spell is rewritten, the principal sees both versions of it.

# Reason

The reason says what the page is good for. It can be a mistake that the page prevents, an action that an agent will do differently, or an earlier rule that the page replaces. In the example, the mistake would be to call every blow against an enemy an interrupt.

The page states only the general aim. A private motive stays in the conversation.

# Reader

A [reader](/language/reader) has to learn two things from the proposal: what the word means and what consequence the merge has. In the example, these are what an interrupt is and that this meaning is valid after the merge.

## Fresh agent

A fresh agent knows only the page and nothing of the conversation. If it cannot tell from the page what the hero does to the enemy, a part is missing. Then the page needs a revision.

## Missing heading

The [check](/agents/check) is a program that compares the page with its folder. It finds a missing heading before the principal reads the page.

# Decision

The decision is the principal's. An open pull request creates no obligation. A closure without a merge is no acceptance, so a closed offer has to be submitted again before it can be accepted.

## Correction

A correction to the same question stays in the same proposal. For example, the sentence about the hero may be unclear. Then the agent has it written again and does not open a second pull request.

## Separate choice

A separate choice gets a separate proposal. What an interrupt is and what an enemy is are independent of each other, so each gets its own vote. In a single proposal, the principal could not say yes to one and no to the other.

# Acceptance

An acceptance takes the offer unchanged. The law of contracts has the same idea in the [mirror image rule](https://www.law.cornell.edu/wex/mirror_image_rule). If a single word of the page changes, a new decision is needed. A yes to “stops a spell” is not a yes to “delays a spell”.

# Attempt

Each attempt at the page is a commit, which is one recorded version. It is written by a fresh writer, an agent that knows the names in the folder but not the conversation. So the proposal for `game/interrupt` can contain several commits, one for each attempt.

# Merge

The merge is the principal's yes, and only the principal gives it. It makes the text valid: from then on, *interrupt* means here what the page says.

## Publication

A branch is a name for the newest version in a line of work. A merge into the public branch is also a [publication](/web/publication), which makes the page open to everybody. A merge into a private branch publishes nothing.

# Other effect

An [effect](/agents/effect) is a step that needs the principal's yes. Apart from the publication, the merge approves none. If the page about the interrupt also named a program to install, the merge would accept only the text. For the installation, the agent would need a separate consent.
