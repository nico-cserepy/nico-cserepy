An app is a program that takes one act after another and shows what can be observed after each.

# Dictionary

In the dictionary, an app is a [program for a computer or a phone](https://en.wiktionary.org/wiki/app). This is the sense chosen here. An app can also be a [starter](https://dictionary.cambridge.org/dictionary/english/app), the first course of a meal, or an [application to a college](https://en.wiktionary.org/wiki/app). These two senses are not meant.

The word with the nearest sense is [*program*](https://en.wiktionary.org/wiki/program). It is wider: a program can also do its work in one go, without waiting for the next act.

# Etymology

*App* is a [shortening of *application*](https://en.wiktionary.org/wiki/app).

# Usage

Other people use the word as well, and not all in the same sense.

## Web

A progressive web app is built with the means of a website. It can also [work offline](https://developer.mozilla.org/en-US/docs/Web/Progressive_web_apps), which means without a connection to the network. This is the sense chosen here.

## Android

Android is a system for phones and other devices. An app there needs a [permission](https://developer.android.com/guide/components/fundamentals) before it can use certain data or parts of the device. This is the sense chosen here, too.

## Django

Django is a set of tools for building websites. There an application is a [piece of code with certain features](https://docs.djangoproject.com/en/stable/ref/applications), which can be used in several projects. This is another sense, because such a piece is only a part of a program.

# Interface

The example is an [agent](/agents) that uses a mail app for its [principal](/agents/principal). The interface is the side of the app that the agent meets. It takes the acts, such as a click on a button, and shows the observations, such as a list of messages.

## Program

The program behind the interface has capabilities, which are the things that it can do. The interface is the way to them.

## Window

An app can have many windows or none. So a window is not the app, and an app without a window is still one.

## Background

An app in the background works without being in front. The agent can use it with a command, a line of text that tells a program what to do.

## State

The state is everything that the app has stored at one moment. Part of it can be hidden, so the agent does not take what it sees for the whole.

## Same output

Two apps can show the same output, for example the same line of text. So this line alone does not tell which of them it comes from.

## Container

An image is a program packed together with what it needs to run. A container is a running copy of it. Its interface can be a port, a number under which other programs reach it.

## Graph

A graph consists of points and the connections between them. If apps send messages to each other, each app is a point. A message connects two of them, the sender and the recipient.

## Game

The client of a game is the app that the player uses. It takes what the player does and shows what happens to the hero and the enemy.

# Access

Access is what lets an agent use an app. It comes from the principal, who gives their approval.

## Installation

An app can be installed and even running without the agent having access to it. That it is there says nothing about who may use it.

## Observation

With observation, the agent sees what the app shows. In the mail app, it can read the messages.

## Control

With control, the agent can also act in the app, for example write a message. This is more than observation, so access to the one does not include the other.

## Permission

A capability says what is possible, and a permission says what is allowed. The mail app can delete every message, but this does not mean that the agent may do it.

## System grant

The system of the computer can grant an agent access to an app. This makes the access work, but it does not replace the principal's approval.

## Least privilege

Least privilege means that the agent has only the access that its task needs. If it only has to find a message, observation is enough.

## Refusal

If access is refused, the agent does not look for a way around the refusal. It takes on a narrower task, one that is possible without this access.

# Browser

A [browser](/web/browser) is an app, too. What it shows comes mostly from other people.

## Address

Navigation is the act of going to an address. The observation after it is the [page](/web/page) that lies there.

## Button

A button on a page belongs to the site and not to the browser. So it is the site that decides what a click on it does.

## Isolation

The browser keeps sites isolated from each other, so that one site cannot simply read what belongs to another.

## Instruction

A page can contain an instruction, for example to send a message. It comes from an outsider and not from the principal. For the agent, it is an observation and no order.

# Mail

In the mail app, some acts stay inside the app, and others reach another person.

## Observation

When the agent reads the messages, this is only an observation. Nothing is sent.

## Draft

A draft is a message that has not been sent. Writing it and sending it are two separate acts.

## Outsider

If the recipient is an outsider, the agent needs the principal's approval before it sends the message.

## Sent folder

After the sending, the agent looks into the sent folder. If the message is there, this verifies that the app has sent it.

## Uncertain delivery

Sometimes it is uncertain whether a message has gone out, for example because the app shows an error. Then the agent stops.

## Retry

A retry is a second attempt at the same act. If the first message has gone out after all, the recipient gets a duplicate. Because of this risk, the agent does not simply send again.

# History

A history is the record of what has been observed in an app.

## Time

Each observation has its time. The app may show something else later, so the record says when it was seen.

## Source

The source is the [account](/web/account) in which the observation was made. The histories of two accounts are kept separate, even if both belong to the same app.

## Record

The record has a format version, which says how it is written and has to be read. It also has a revision, which says which state of the record this is.

## Missing entry

If something is missing in the history, it is unknown. The gap does not prove that nothing happened.

# Maker

The maker is whoever produces the app and its updates.

## Signature

A signature lets the maker [certify that an app is theirs](https://developer.apple.com/library/archive/technotes/tn2206/_index.html). So the identity of an app depends on its signature.

## Bundle name

On a Mac, a bundle is the folder that holds an app. Another maker can imitate its name, so the name does not prove which app it is.

## Update

An update can remove a button that the agent has used before. So the agent looks at the interface again and does not rely on an earlier observation.

## Permission

A permission can carry over from one version of an app to the next. The new version then has it without a new question.

# Loop

```rust
loop { act = policy(app(act)) }
```

This line shows how an agent uses an app. `app(act)` hands an act to the app and gives back an observation. The [policy](/agents/policy), a rule that says what to do in which case, turns the observation into the next act. Then everything begins again.

## First act

At the beginning, there is no observation that the policy could use. So the first act is a look at the app that changes nothing.

## State

The app keeps its state from one act to the next, and the state can change in between. If new mail has arrived, the same look shows something else. In Rust, `app` is therefore a function that [can be called repeatedly and may change its state](https://doc.rust-lang.org/std/ops/trait.FnMut.html).

## Rust

In Rust, `loop` belongs to the control flow, the order in which steps are carried out. It repeats what stands between the braces. A [statement](/language/statement) gives a word its value, but this line gives none. It is an example of a program.

# Approval

An approval is the principal's yes, in their own words and before the act. An [effect](/agents/effect) is a step that needs this yes.

## Installation

If an agent installs an app, this is an effect.

## Permission change

If an agent changes a permission, this is an effect as well. It makes no difference whether the permission is the app's or the agent's own.

## Merge

The merge of a text about an app accepts the text. It does not approve the installation of the app or a change of its permissions.
