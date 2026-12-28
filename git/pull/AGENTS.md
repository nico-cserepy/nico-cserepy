A pull is the step in which a human [principal](/agents/principal) takes a [proposal](/agents/proposal) into the accepted text with their own hand.

# Etymology

*Pull* goes back to an [English word](https://en.wiktionary.org/wiki/pull) that means *to draw*. Whoever draws a thing brings it towards themselves, and this direction is still in the word today.

# Dictionary

In the dictionary, a pull is a [motion inwards](https://en.wiktionary.org/wiki/pull), towards whoever pulls. This is the sense chosen here, because the principal draws a proposal into the accepted text. The word can also mean a [stretch](https://www.merriam-webster.com/dictionary/pull), which is not meant.

The word with the nearest sense is [*push*](/git/push). A push is a [motion outwards](https://www.merriam-webster.com/dictionary/push), away from whoever pushes. Here the two belong together: an [agent](/agents) pushes a proposal, and the principal pulls it in. But many things can be drawn in, so other people use the word for something other than a proposal.

# Usage

The three examples begin with the sense that is furthest from the one here.

## Container

Docker is a program for containers, which are closed-off places where a program runs. There a pull is the [download of an image](https://docs.docker.com/reference/cli/docker/image/pull), a program packed together with what it needs. Something is drawn in, but it is not a change to a text. With Git, it is a change that is drawn in.

## Git

[Git](/git) is a program that records versions. Its command `git pull` fetches changes and [integrates them](https://git-scm.com/docs/git-pull) into a branch, which is a line of work with a name. This is closer, but whoever gives the command only updates their own copy. If a change is meant for a branch that belongs to somebody else, they have to be asked.

## GitHub

GitHub is a website for projects recorded with Git. There somebody asks with a [pull request](https://docs.github.com/en/pull-requests/collaborating-with-pull-requests/proposing-changes-to-your-work-with-pull-requests/about-pull-requests) for a change to be taken in. A proposal here has this form. The step that takes the change in is called a merge, and it is what this dictionary means by a pull. The request only asks, so somebody must still decide.

# Decision

In the typical case, an agent has written a text, and its principal decides whether the text is accepted. For this, the principal must first have the text before them.

## Push

With a push, the agent sends the text as a proposal. The proposal is now pending, which means that it waits for a decision, and the accepted text is still the old one. If the agent finds a mistake, it pushes a correction. So the proposal can change while it is waiting.

## Whole text

That is why the decision is about one exact version. The principal reads the whole text of this version, and not only a summary. If a correction arrives after the reading, there is a new version, and the principal has not read it yet. Once they know the version before them, they can answer.

## Human principal

The answer comes from a human. In other cases a company or a computer can be a principal, too, but a pull needs a person. This person takes the step with their own hand and does not have it done by somebody else.

## Merge

The step is the merge. It turns a pending offer into an accepted text, and with it the proposal ends. The merge is small compared with the work before it, and nearly all of that work was the agent's. So it might seem that the agent could take this last step as well.

# Agent

An agent never merges. The merge is the answer to an offer, and whoever makes an offer cannot also accept it in the other's place. This is true even when nothing seems to speak against the text any more.

## Passing check

A [check](/agents/check) is a row of questions about a proposal that a computer answers. If every answer is yes, the check has passed. This is no exception to the rule, because the check does not say whether the text is true. To find that out, somebody has to read it.

## Review

In a review, somebody reads the text and judges it. A good review is no exception, either. It is advice for the principal, who can still say no. Nor does it matter who has given the advice, even if it was an agent that did not write the text.

## Other agent

Such an agent would not be accepting its own offer. But the rule is for every agent, so another one may not merge, either. Otherwise two agents could accept each other's proposals, and the principal would have decided nothing. Only the principal is left, and they might want to hand the step over.

## Command

The principal can command the agent to merge. Even this is no exception: the agent does not merge but shows the principal where the proposal is. Yet whoever gives such a command has already said a kind of yes, and it is not clear at once how far this yes reaches.

# Limit

A yes has a limit on two sides. Not every yes is a merge, and the merge is not a yes to everything.

## Chat

A yes in the chat is no merge. It tells the agent what the principal wants, but the proposal is still pending, and the old text is still valid. The proposal stays in this state until the principal merges or closes it.

## Closure

A closure ends the proposal without a merge. It is no acceptance, even if the principal has praised the text before. So the merge alone accepts, and what it accepts is a text. This matters when the text speaks of something that an agent could do.

## Payment

A text can say that something has to be paid for. The merge accepts this sentence, but it does not allow the payment. A payment is an [effect](/agents/effect), a step that needs a yes of its own from the principal. It is not the only step of this kind that a text can name.

## Install

A text can also name a program that is useful for the work. The install needs a separate approval, too, because the merge has accepted only the words about the program. So what the merge gives the agent is the accepted text, and the agent still has to get it.

# Copy

An agent works in its own copy of the [repository](/git/repository), the collection of files whose versions Git records. The merge does not happen in this copy, so the old text is still there afterwards.

## Fetch

With a fetch, the agent gets the recorded versions that are missing in its copy. The accepted text is now among them. But the files with which the agent is working have not changed yet.

## Local update

The local update brings these files to the accepted version. The command `git pull` does the fetch and the update together. In spite of its name, it is no acceptance, because the principal has already decided and the agent only follows. So an agent may use the command, as long as the change goes only into its own copy.

## Accepted branch

The accepted branch is the one into which the principal merges. An agent reads from it but does not write to it. Its own work goes onto another branch and becomes a proposal. So whatever stands on the accepted branch has come there through the principal's decision, and an agent can rely on it.

# Source

For an agent, a source is the place where it finds out what is valid. After the pull, this place is the accepted text.

## Accepted text

The accepted text comes before the chat and before an old draft. Both can contain sentences that the principal never accepted. In a dictionary, such a text says what a word means, and an agent needs it as soon as it meets the word.

## Lookup

The agent then looks the word up in the dictionary and uses the accepted meaning. It need not have been there when the text was written. So the text also reaches agents that know nothing of the proposal.

## Next agent

The next agent reads the text and does something differently from the agents before the merge. This changed behaviour is what the pull is good for. If the principal wants to know why an agent has acted in this way, it has to be clear which version it has read.

## Commit

A [commit](/git/commit) is one recorded version, and its [hash](/git/hash) is a number calculated from its content. With the hash, the agent names exactly the version that it has followed. If the accepted branch now has another hash, a newer version has been recorded there.

## New version

The agent reads the new version before it goes on. What it remembers of the old one may no longer be true. A new version can add something, but it can also take back what was accepted before.

## Reversal

If the principal no longer wants an accepted text, a new proposal takes it back. Until this proposal is merged, the text remains valid. So the way back is the same as the way in: an agent pushes, and the principal pulls.
