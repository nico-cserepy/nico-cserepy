A push is the step with which an [agent](/agents) sends a change to a [repository](/git/repository) and asks its [principal](/agents/principal) to decide about it.

# Etymology

*Push* goes back to a Latin word that means [*to strike*](https://en.wiktionary.org/wiki/push).

# Dictionary

In the dictionary, a push is a [motion forward](https://www.merriam-webster.com/dictionary/push) or an [effort](https://en.wiktionary.org/wiki/push). Both senses fit here, because the change moves forward and the agent has to do something for it. A push can also be [pressure](https://www.merriam-webster.com/dictionary/push), which is not meant.

The word with the nearest sense is *shove*. A shove uses [force](https://www.merriam-webster.com/dictionary/shove), but a push here leaves the decision to the principal.

# Usage

Other people use the word as well, and not always for something that waits for a decision.

## Git

[Git](/git) is a program that records versions. Its command `git push` sends a [branch](https://git-scm.com/docs/git-push), or line of work, to another repository. A push here makes use of this, but the command asks nobody for a decision.

## Container

A container is a program that runs together with everything it needs, and an image is the package from which it starts. With the command `docker image push`, somebody [uploads an image](https://docs.docker.com/reference/cli/docker/image/push) to a [registry](/git/registry), which is a store on the web. This is a delivery and not a question.

## Browser

A [browser](/web/browser) is a program that shows pages from the web. With the Push API, a program on the web can receive a [message](https://developer.mozilla.org/en-US/docs/Web/API/Push_API) that a server, another computer, has sent. What is pushed there is a message, and here it is a change.

# Change

The agent proposes the change, and the principal decides about it. But not everything that a principal wants calls for a change.

## Lasting

If something is meant to last, the agent proposes a change by default. This is so with a rule that other agents are to follow later.

## Single use

If something is meant for a single use, nothing is changed. The agent does it this once, and there is no push.

# Example

The example is the folder [`agents/check`](/agents/check). A check is a row of questions about a [proposal](/agents/proposal) that a computer answers.

The principal wants two new rules there. One is about the word limit for a paragraph, and the other is about the spelling of a heading. Both are meant to last, so both call for a change, unless somebody has already made it.

# Lookup

Before the agent writes anything, it looks up what is already there.

## Accepted rule

If an accepted rule already says the same, the agent does not write a duplicate. Then there is nothing to push.

## Earlier rule

If an earlier rule says something else, the new one replaces it. So there are never two word limits for the same paragraph.

## Open request

A pull request asks for a change to be taken in, and it is open until it has been decided. If an open one is already about the word limit, the agent corrects it and does not begin another.

# Split

How many requests are needed depends on the number of choices and not on the amount of text.

## Same question

Changes that belong to the same question go into the same request. The new word limit and the sentence that explains it are one question.

## Independent choice

An independent choice gets a separate request. The principal may want the new word limit and not the new spelling. In a single request, they could not say yes to one and no to the other.

## Several files

One choice can change several files. If the word limit stands in three of them, it is still one choice, because the three belong together.

## One line

A single line can contain two choices. If it sets both the word limit and the spelling, the agent takes it apart, and each half goes into its own request.

# Branch

Each request needs a place where its change lies, and this is a branch.

## Own branch

The agent works on a branch of its own. It does not write to the branch of the principal.

## New commit

A [commit](/git/commit) is one recorded version. If the agent corrects the change, it adds a new commit and does not overwrite an earlier one. So the first attempt at the word limit can still be seen after the second.

## Alone

A branch alone is incomplete. It contains the change, but it does not ask the principal anything.

# Request

The pull request puts the question. It has to show the principal what they are deciding about.

## Diff

The diff shows what the change takes away and what it adds. It does not show why, so the agent gives the reason as well.

## Line

If the agent refers to a single line, it gives a [link](/web/link) that contains the commit. Such a link still leads to the same line when there is a newer version.

## Expected effect

The agent also says what it expects the change to do. With a lower word limit, for example, the paragraphs should become shorter.

## Number

Each pull request has a number. With it, everybody can say which of the two requests they mean.

# Reply

The [reply](/agents/reply) is the message in which the agent tells the principal the result of its work.

## Link

The reply contains the link to the request. The link does not say how the agent has understood the principal's wish, so the reply adds this interpretation.

## Assumption

If the agent has assumed something, the reply says so. It may have taken the word limit to be valid for code, too, although nobody had said this.

## Mistake

If the agent has made a mistake, the reply names it.

## Blocked push

A push can be blocked. Then the reply says that the work is still only in the agent's own copy. Nothing has been sent, so the principal cannot decide about it yet.

# Boundary

Even a push that succeeds accepts nothing and does not allow any further step.

## Merge

The merge takes the change into the accepted version. Only the principal does it.

## Publication

A [publication](/web/publication) makes something open to everybody, and it needs the principal's approval. A push can be one even before the merge, for example if everybody can read the repository. Then the agent asks before it pushes.

## Private draft

A draft in a private repository is not open to everybody. The agent may push it without asking, as long as this starts no deployment, which would put it on the web.

## Installation

A change can name a program to install. Neither the push nor the merge approves the installation. It is an [effect](/agents/effect), a step that needs the principal's yes, so it gets a separate approval.
