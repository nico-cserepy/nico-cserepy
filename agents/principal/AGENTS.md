A principal is somebody who has means of their own, such as money, and decides about their use, either alone or through an [agent](/agents).

# Etymology

*Principal* goes back to the Latin [*principalis*](https://en.wiktionary.org/wiki/principal), which means *first*.

# Dictionary

In the dictionary, a principal can be somebody who [gives an agent authority](https://en.wiktionary.org/wiki/principal), which is the right to act for them. This is the sense chosen here.

The nearest word is *agent*, and the two are easily confused. The agent acts, and the owner of the means decides.

A principal can also be the [head of a school](https://dictionary.cambridge.org/dictionary/english/principal) or the money that is lent in a [loan](https://dictionary.cambridge.org/dictionary/english/principal). These two senses are not meant.

# Usage

Other people use the word as well, and not all of them mean somebody who has an agent.

## Law

In law, a principal is one side of an [agency](https://www.law.cornell.edu/wex/agency), the relationship in which one side acts for the other. This is the meaning here.

## Java

Java is a programming language. There a principal stands for an [identity](https://docs.oracle.com/en/java/javase/21/docs/api/java.base/java/security/Principal.html), so it says who somebody is. This is another meaning, because it does not say what belongs to them.

## AWS

AWS is Amazon's service for computing over the internet. In its rules, the principal is the one whose [access](https://docs.aws.amazon.com/IAM/latest/UserGuide/reference_policies_elements_principal.html) is allowed or denied. This is another meaning, too, because somebody with access need not be the owner.

# Owner

```rust
means && decision
```

The example is the owner of a [repository](/git/repository), a folder whose versions are recorded. An owner has means and makes the decision about them. The sign `&&` stands for *and*, so the line is true only if both parts are true.

## Means

Means are what the owner has for their own use. In the example, this is the repository. Money is another means, and so is a promise. The owner can exclude everybody else from their means, even somebody with a borrowed key, which is access that is only lent.

## Decision

The owner decides who else may use the means. They also decide about a [proposal](/agents/proposal), a text that an agent offers them for the repository. Their yes is the merge, the step with which the text is accepted.

## Company

The owner is a person or a company. In a company, the management makes the decision.

## Without an agent

An agent is optional. The owner can use their own means without one and is a principal all the same. Only when somebody else is to use the means does that person or agent need access.

# Access

Access lets somebody use means that belong to another. It rests on the consent of the owner.

## Consent

The owner can give their consent or refuse it. They can also withdraw it later.

## Withdrawal

A withdrawal can come while an agent is still working on its task. Then the agent stops.

## Administrator

An administrator looks after a repository that belongs to another owner. They have a borrowed key and decide which other users may enter. This looks like ownership but is none. Access does not show, either, whether somebody uses it for the owner or for themselves.

# Reader

A [reader](/language/reader) can have permission to read the texts in the repository. They do this for their own purpose. So the permission alone does not make them an agent of the owner.

## Unauthorised copy

Somebody who makes an unauthorised copy does not even have the owner's consent. An agent has this consent, and it does not act for its own purpose.

# Agent

```rust
consent && behalf
```

An agent acts with the owner's consent and on the owner's behalf. If one of the two is missing, the line is false, and nobody is the owner's agent.

## Consent

The consent has two sides. The owner consents that the agent acts for them, and the agent agrees to do so.

## Behalf

On behalf of the owner means in the owner's place and for them. In the example, the agent writes the proposal on the owner's behalf.

## Task

The task of the agent lies in the [names](/language/name) in a folder, from which the text is made. Another task can lead to somebody outside, with whom the agent makes an agreement.

# Agreement

An agreement that the agent makes on the owner's behalf [binds the owner](https://www.law.cornell.edu/wex/agency).

## Order

An order is such an agreement. For example, the agent orders a review of the proposal from somebody outside. The order is authorised if the owner has approved the amount and the agent keeps to it. Since the owner is bound by what the agent does, they have a reason to look at its work.

# Review

The difficulty of relying on somebody who acts for you is called the [principal–agent problem](https://en.wikipedia.org/wiki/Principal%E2%80%93agent_problem). It has two causes.

## Different interest

The agent can have a different interest from the owner. If it works for a fee, it may care about the fee, while the owner cares about the result.

## Better knowledge

The agent knows more about its work than the owner does. So the owner checks the result and, in the example, reads the proposal before the merge. This becomes harder to survey when the agent gives a part of the work to another agent.

# Writer

The writer is an agent that writes the text of the proposal. It has its assignment from another agent, which makes it a subagent. Where it first uses a word that has a page here, it sets a [link](/web/link) to this page.

## Consent

A subagent needs consent as well. The owner consents that it is used, and the writer agrees to the assignment.

## Two principals

The writer has two principals, the owner and the agent that gave the assignment. This agent decides about the assignment and sets the task, which is the text. It also has a means of its own, namely its promise to the owner to review the text. So it is a principal, too.

## Conflict

If the two principals want different things, the [owner comes first](https://ww3.ca2.uscourts.gov/decisions/OPN/24-2090_opn.pdf). The source for this is the decision of a court.

The file with the decision has the SHA-256 [hash](/git/hash) `4abee1535133ed0ac2e2b079c9e8c5eb5bb2c3646ea377b368b147b09ffc65fa`. This is a number calculated from the content, and with it everybody can check that they have the same file.

## Effect

An [effect](/agents/effect) is a step that needs the principal's yes. For the writer, this is the approval of the owner, and the yes of the other agent is not enough. If even an agent can be a principal, a computer can at least be compared with one.

# Computer

The comparison with a computer is an analogy. In it, the agent is an [interpreter](/computer/interpreter), a program that translates between a person and a computer. It passes on a command and brings back the reply.

## Two principals

Like the writer, the interpreter has two principals. The owner gives the command, and the computer has to consent to it.

## Means

The computer has means, too. They are its [processor](/computer/processor), the part that carries out the instructions.

## Command

A command is like a proposal: the computer checks it before it carries it out.

## Decision

The decision can be a refusal. It comes from the operating system, the program that manages the computer, or from the kernel, which is the core of the operating system.

## Power button

The computer itself has an owner, and the owner has the power button. With it, they can switch off the computer, even if it has refused their command.
