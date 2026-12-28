A thread is a series of messages in which an [agent](/agents) and its [principal](/agents/principal) work on one task.

# Dictionary

In the dictionary, a thread can be a [series of messages](https://www.merriam-webster.com/dictionary/thread) about one topic. This is the sense chosen here.

## Nearest sense

The word with the nearest sense is *message*. A message is a [single communication](https://www.merriam-webster.com/dictionary/message). A thread consists of several messages that belong together.

## Other sense

A thread can also be a [thin fibre](https://www.merriam-webster.com/dictionary/thread), for example for sewing, or a [line of reasoning](https://en.wiktionary.org/wiki/thread) that runs through a text. These two senses are not meant.

# Etymology

*Thread* goes back to an old word for a [twisted strand](https://en.wiktionary.org/wiki/thread).

# Usage

Other people use the word as well, and not all of them mean messages.

## Mail

A mail program can [group messages into threads](https://www.rfc-editor.org/rfc/rfc5256), so that a mail and the answers to it stand together. This is close to the sense chosen here, but a mail thread need not have a task.

## Chat

Google Chat is a program in which people write to each other. There a thread holds the [replies to a message](https://support.google.com/chat/answer/12176589). This is close to the sense chosen here, too.

## Program

In the programming language [Python](/computer/python), a thread is a part of a program that is [executed beside other parts](https://docs.python.org/3/library/threading.html). This is another sense, because it consists of steps and not of messages.

# Task

The example is an agent that writes a [page](/web/page) for its principal. The page is the task, and all the messages about it form the thread.

## Starter

The starter is whoever opens the thread and gives the task. This makes the starter a principal of the agent in the thread. The starter can itself be an agent. Then the person for whom both agents work is a principal, too, and comes first if the two want different things.

## Dialogue

The thread is a dialogue. The principal can write to the agent there, and the agent answers in the same place.

## Visible history

The history is all the messages so far. The principal can see it, even if another agent has started the thread.

## One purpose

A thread has only one purpose, in the example the page. Its title is a noun that says what the thread is about.

## Own worktree

A worktree is a folder in which [Git](/git) lays out the files of a project for work. Each thread has a worktree of its own, so two agents do not change the same files on the computer.

# Brief

The brief is the message with which the starter gives the task. The starter writes it in its own words.

## No transcript

A transcript would be a copy of the starter's earlier conversation. The new thread does not get one. So whatever the agent has to know must stand in the brief.

## Inputs

The inputs are what the agent needs for the work. For the page, these are the sources, for example.

## Expected result

The brief says what the result should be. It also gives a [test](/computer/test), with which the agent can find out whether the result has been reached.

## Same dictionary

The starter and the agent use the same dictionary. So a word in the brief means the same to both.

## Same contract

A contract is an agreement that both sides keep to. The same contract holds for the starter and for the agent in the new thread.

# Split

A split divides work between threads. Whether a step gets a new thread depends on how it is connected with the rest.

## Independent work

Independent work needs no result from the current thread. If a second page has nothing to do with the first, it gets a new thread.

## Dependent step

A dependent step needs the result of the step before it. The correction of a page, for example, needs the finished draft. So it stays in the same thread.

## Small lookup

A small lookup, such as a search for one address, stays in the same thread, too.

## Hidden helper

A hidden helper is an agent whose work the principal cannot see. It is forbidden. An agent that helps has a thread with a visible history.

# Progress

While the work is going on, the agent reports its progress in the thread.

## New step

Each report tells of a new step. It does not repeat what is already in the thread.

## Misreading

If the agent has misread the task, it says so and corrects its work.

## Violation

If the agent has broken a rule, this belongs in the report as well.

## Model

The model is the part of the agent that works with language. Its effort is how much it calculates before it answers. The report says which model is working and with how much effort.

## Shared budget

All the threads use the same budget, so what one thread uses is missing in the others. The agent sets its pace accordingly.

# Decision

Some things are not for the agent to decide. Then the principal makes the decision in the thread.

## Question

The agent asks a question when it needs an approval. This is the case before an [effect](/agents/effect), a step that needs the principal's yes.

## Dilemma

A dilemma is a choice in which every option has a disadvantage. The agent shows the principal the options and what speaks against each.

## Recommendation

The agent says which option it recommends and gives the reason. The principal can then agree or choose another one.

## Silence

Silence is no consent. If the principal does not answer, the question stays open, and the agent does not take the step.

## Merge

A merge accepts a proposed change. Only a person may do this, and an agent may not, even if it has written the change itself.

# Record

The messages show how the work went. The record shows what has come of it and where this can be found.

## Lasting change

A lasting change is made through a proposal. This is a pull request, in which somebody asks for a change to be accepted. The new page, for example, becomes a proposal and does not remain only in a message.

## Proposal number

Each proposal has a number. In the thread, the number is a [link](/web/link) that leads to the proposal.

## Proposals

If there are several proposals, the agent lists them in the order in which the principal should review them.

## Check

A [check](/agents/check) is a row of questions about a proposal that a computer answers. Its result comes before the review by a person.

## Link

A link serves as evidence. With it, the principal can see for themselves whether what the agent says is true.

## Merge

The merge gives the proposal a new status. The record says whether a proposal is still open or has been merged.

## Sync

In a sync, the agent brings the record up to date. It looks at the branch, which is the line of work in Git, and at the requests that are still open.

## App link

A link to an [app](/computer/app) remains a simple link. The app is not embedded, which means that it is not shown inside the message.

# Review

When the agent has finished, somebody has to look at the result. In the example, this is the draft of the page.

## Starter

The starter reads the result itself and does not rely on the agent's word. Then it reports to its principal.

## Child

A child is a thread that was started from another one. The child gives its own reply, and the starter does not write it in its place.

## Correction request

If something is wrong with the result, the starter sends a correction request. It sends this only to a child of its own.

## Another starter

A thread can also belong to another starter. An agent that has not started it sends it no message.

## Subagent

A subagent is an agent that works for another agent. Its work stands in its own thread, so a short reply to the starter is enough.

## Mistake

If the review finds a mistake, the mistake is corrected. Only then is the result finished.

# Settlement

A thread is settled when nothing in it is waiting for an answer. Two things are needed for this.

## No open question

Every question has been answered. A question about which the principal has said nothing is still open.

## No open proposal

Every proposal has been either merged or closed. As long as the proposal for the page is open, the thread is not settled.

## History

The history is kept after the settlement. So the principal can still read later how the page came about.
