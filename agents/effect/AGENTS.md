An effect is a step for which an [agent](/agents) needs the yes of its [principal](/agents/principal).

# Etymology

*Effect* goes back to the Latin [*effectus*](https://en.wiktionary.org/wiki/effect), which means *accomplishment*. An accomplishment is something that has been done, and the ordinary sense of the word is still close to this.

# Dictionary

In the dictionary, an effect is a [result](https://dictionary.cambridge.org/dictionary/english/effect). In the plural, the word can also stand for somebody's [belongings](https://en.wiktionary.org/wiki/effect). Neither sense is the one chosen here.

Here an effect is the step itself, as the first sentence says. An agent takes the step, and the principal has to approve it. The nearest word is therefore *cause*, because a cause is what brings about a result.

# Usage

Other people use the word for something else, but each of these three uses has something in common with the one here.

## Program

A part of a program can calculate a value and hand it back. If it also changes something outside itself, this is called a [side effect](https://en.wikipedia.org/wiki/Side_effect_(computer_science)). Here, too, it matters what a step changes, but a side effect needs nobody's yes.

## React

React is a set of tools for building the interface of a program, which is the side that its users see. There an effect connects a part of the interface with an [external system](https://react.dev/reference/react/useEffect). It reaches something outside, as some of the steps meant here do.

## AWS

AWS is a service that rents out computers over the internet. In its rules for access, the effect is either [*allow* or *deny*](https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_policies_elements_effect.html). There the word stands for the answer, and here it stands for the step that needs one.

# Four kinds

Four kinds of steps need the principal's approval:

- an installation, which sets up a program
- a change of a permission, which says what somebody or something may do
- an irreversible step, which cannot be undone
- a step that reaches an outsider, who is anybody except the principal and the agents of the same principal

## Step

The four kinds are a test for each step of an agent. If the step belongs to one of them, the agent needs the approval of the principal.

## Overlap

A step can belong to several kinds at once. Any one of them is enough to make it an effect.

## None

A step that belongs to none of the four kinds is exempt, so the agent may take it without asking. An example is a local draft, a text that lies only in the agent's own copy. Much of an agent's work can begin in this way.

# Proposal

In the typical case, an agent makes a [proposal](/agents/proposal) to its principal. It offers the folder of a word, together with a [page](/web/page) that explains the word. The page names an extension for an editor. An editor is a program for writing, and an extension is an addition to it.

## Rehearsal

In a rehearsal, the agent tries everything out beforehand. It works on a draft in a local copy, and the install is only simulated. So the rehearsal has no effect. It is different when the extension is really installed.

# Installation

The installation of the extension is an effect. The extension is still in the editor after the task for which the agent wanted it.

## App

An [app](/computer/app) is a program that takes one act after another and shows what happens. Its installation is an effect, and so is the installation of a system package, which is software for the system of the computer.

## Background job

A background job is a program that works without being in front. A login item is a program that starts when somebody logs in. To set up either of them is an installation, too.

## Dependency

A dependency is something that a program needs in order to run. The agent may install it without asking in a disposable workspace, a place that is thrown away after the work. This exemption holds only if the step has no other effect.

# Permission

An extension can also be given access to a folder. If a setting allows this, the access is not for one time only but can be repeated. So the change of the setting is a change of a permission, and the agent needs approval for it.

## Grant

A grant gives a permission. It needs the principal's yes, even if the extension is already installed.

## Withdrawal

A withdrawal takes a permission away. This is a change as well, so it is also an effect. A grant can be followed by a withdrawal, but not every step has such a way back.

# Deletion

A deletion removes something, for example a draft of the page. Whether it is an effect depends on what is left afterwards.

## Only copy

If the draft is the only copy, nothing is left. The deletion is then an irreversible step and needs approval.

## Overwrite

An overwrite puts new content in the place of the old. The old content is gone afterwards, so an overwrite counts as a deletion.

## Spare copy

The deletion of a spare copy is exempt if it has no other effect. But somebody can lose their access through it, and this is a change of a permission. Then the agent has to ask, although the content still exists. This leaves the last of the four kinds, in which it matters whom a step reaches.

# Outsider

What the agent does for its principal can also reach other people. Not everybody whom it reaches is an outsider.

## Exclusion

The principal is not an outsider. Nor is another agent, as long as it has the same principal.

## Mail

The author of the extension is an outsider. If the agent wants to send the author a mail, it needs approval first.

## Private repository

A [repository](/git/repository) is a collection of files whose versions are recorded. A private one is open only to certain people, but an outside collaborator can be among them. This is somebody from outside who has been given access, and they count as an outsider. A repository can also be open to everybody.

# Publication

A [publication](/web/publication) makes something open to everybody. If the page lies in a public repository, it reaches outsiders, so its publication is an effect.

## Push

With a [push](/git/push), the agent sends a change to a repository. This can start a deployment, which puts the change on a website. The approval must then be there before the push.

## Private repository

The agent may push a proposal to a private repository and open a pull request, which asks for the change to be taken in. This is exempt under three conditions: there is no deployment, no outsider is reached, and there is no other effect. The proposal then lies before the principal.

## Merge

The merge is the step with which the principal accepts the proposal. If the proposal names the publication, the merge is also the approval for it. It approves only the publication and no other effect. So it does not approve a payment for the extension, either.

# Payment

An extension can cost money, and the money goes to its seller. The seller is an outsider, so the payment is an effect.

## Approval

The principal approves the payment in their own words and names the amount.

## Separate approval

The payment and the installation need separate approvals. Whoever has said yes to the extension has not yet said yes to its price.

## Higher price

If the price turns out to be higher than the amount named, the agent needs a new approval.

## Approved policy

A [policy](/agents/policy) is a rule that says in advance what to do in every case of one kind. With an approved policy, the agent need not ask about each payment. The policy names the seller and sets a limit for the price, and the payment must be a case that it covers.

# Approval

For every effect, the approval is the principal's yes, in their own words and before the step.

## Approved policy

An approved policy is such a yes for every step that it covers. For any other effect, the agent has to ask.

## Unclear effect

Sometimes it is unclear whether a step is an effect. Then the agent puts the question to the principal.

## Subagent

A subagent is an agent that works for another agent. Its effects can be approved only by the owner, the principal for whom the whole work is done. The agent that gave it the task cannot say yes in the owner's place. Other things, too, can be mistaken for the owner's yes.

# Mistaken approval

A mistaken approval looks like a yes to the step but is none.

## Merge

The merge accepts the page. If the page names an installation or a permission, the merge approves neither of them.

## Good reason

A good reason speaks for a step. It can help the principal to decide, but it is not the decision.

## Announcement

In an announcement, the agent says what it is going to do. Only the agent has spoken then, and not the principal.

## Other agent

The yes of another agent is not the principal's yes. The step still has to wait for that.
