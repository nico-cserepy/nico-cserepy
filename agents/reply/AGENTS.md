A reply is the message in which an [agent](/agents) tells its [principal](/agents/principal) what has come of a question or a task.

# Etymology

*Reply* goes back to a [Latin word](https://en.wiktionary.org/wiki/reply) that means *to fold back*. Today something else comes back.

# Dictionary

In the dictionary, a reply is a [response](https://en.wiktionary.org/wiki/reply). This is the sense chosen here. A reply can also be an [echo](https://www.merriam-webster.com/dictionary/reply) or a [counterattack](https://en.wiktionary.org/wiki/reply), and these two senses are not meant.

The word with the nearest sense is *answer*. An answer belongs to a [question](https://www.merriam-webster.com/dictionary/answer) and settles it. A reply can also say that the question is still open. What it responds to need not even be a question.

# Usage

Other people also mean a response, but not always to the same kind of thing.

## Mail

In a mail, a reply refers to its [parent message](https://www.rfc-editor.org/rfc/rfc5322). This is the message to which it responds.

## Chat

Google Chat is a program in which people write to each other. There the replies to a message stand together in a [thread](https://support.google.com/chat/answer/12176589). As in a mail, the response is to a message.

## Server

A mail server is a program that receives mail and passes it on. Its reply contains a [code](https://www.rfc-editor.org/rfc/rfc5321). This is further from the sense chosen here, because a code is not enough for a principal.

# Result

The example is an agent that writes a [page](/web/page) for its principal. The page is about the [interrupt](/game/interrupt), an action with which a [hero](/game/hero) stops the [spell](/game/spell) of an [enemy](/game/enemy). What the principal wants to know first is the result, so it stands in the first sentence of the reply. Its form depends on what the principal has asked for.

## Short answer

If the principal has asked a question, the result is a short answer. If the question is still open, the short answer says so. Some questions stay open because only the principal can settle them.

## Decision

Then the result is a proposal for the decision, together with a recommendation. For example, a stun stops all the actions of an enemy, and the question may be whether it counts as an interrupt. The agent recommends a no. The principal can agree or decide otherwise.

## Proposal

The finished page also waits for a decision. It is a [proposal](/agents/proposal), which the principal accepts or refuses. If its [check](/agents/check) has failed or a source is missing, this is part of the result. The reply also names the next step. To take it, the principal has to find the page.

# Proposal

The reply contains a [link](/web/link) to the proposal. The link lies in the first sentence, beside the result, so nobody has to search for it.

## Current state

The reply also gives the current state of the proposal, for example that it is still open. So the principal knows whether a decision is needed. For the decision itself, they need more than a link and a state.

# Prose

The rest of the reply is prose. It consists of whole sentences, and each one leads to the next. So the principal can follow how the agent has come to its result.

## Reason

The agent gives the reason that supports its recommendation and also the objection to it. A stun locks out no group of spells, and this supports the no. The objection is that a stun stops a spell, too.

## Missing reason

If the agent notices that a reason is missing, it investigates before it replies. Not every investigation finds something.

## Unknown

What the agent still does not know, it admits. A gap that is stated cannot be mistaken for a fact.

## Unrelated points

Sometimes two points have nothing to do with each other. Then the reply says this explicitly, so that nobody looks for a connection. It may seem simpler to put such points in a list.

# List

A list puts points one below the other and does not say how they are connected. One point may be that a stun stops a spell, the next that it locks out nothing, and the last that it is no interrupt. The reader has to guess that the second is the reason for the third.

## Format bias

A list can still make a good impression. When a text is preferred for its form, this is called [format bias](https://arxiv.org/abs/2409.11704). So the good impression does not show that the reader has understood the points.

## Paragraph

A paragraph can be a list, too. This is so if its sentences could stand in any order without any loss. Such a list is hidden, while an ordinary one can be recognized by its lines.

# Marks

```rust
!(numbered || heading || divider || bullet || ["|", "<", "```", "!["].iter().any(|start| line.starts_with(start)))
```

A mark is a sign that sets a line apart from prose. This [statement](/language/statement) says whether a line is free of marks. The sign `!` means “not” and `||` means “or”. So the line must not be numbered, a heading, a divider or a bullet, and it must not begin with one of the four signs in the square brackets.

## Line

```rust
world.lines().map(str::trim).all(prose)
```

A reply has many lines, and each of them has to pass. `world` is the text that is tested. The statement divides it into lines and removes the spaces at both ends of each. `prose` is the test above, and `all` allows no exception. For most of its questions, the test needs only the beginning of the line.

## Mark

```rust
line.split(' ').next().unwrap_or("")
```

`mark` is the part of the line before the first space. In ordinary prose, this is simply the first word. The next four statements find out whether it is something else.

## Heading

```rust
!mark.is_empty() && mark.trim_matches('#').is_empty()
```

`heading` is true if the mark consists only of the sign `#`, once or several times. The sign `&&` means “and”. The first half is needed for an empty line, which has an empty mark and is no heading.

## Bullet

```rust
matches!(mark, "-" | "*" | "+" | "•")
```

`bullet` is true if the mark is exactly one of these four signs. They stand before the points of a list that has no numbers. If a list has numbers, two steps are needed.

## Number

```rust
mark.trim_end_matches(['.', ')'])
```

The first step removes all dots and closing brackets from the end of the mark. `number` is what remains. From `3.` and from `3)`, this is `3`.

## Numbered

```rust
mark != number && number.parse::<u16>().is_ok()
```

The second step compares the two. The sign `!=` means “is not the same as”, so at least one dot or bracket must have been removed. The rest has to be a whole number, at most 65535. So `3.` makes a line numbered, but `3` alone does not.

## Divider

```rust
line.len() > 2 && line.trim_matches(['-', '=', '*', '_']).is_empty()
```

A divider is a line that only separates what stands above it from what stands below. For this, the test looks at the whole line. It has to be longer than two signs and may contain only the four signs in the brackets. With this, every part of the test has its value.

# Review

Every reply is tested for marks. A single line with a mark is enough for a no.

## Default

By default, a no means that the reply is refused. The agent then writes it again as prose. This would be wrong if the principal wanted the marks.

## Exception

If the principal has asked for a list, a list is allowed. If a certain format was requested, the reply keeps it and is not written again. In all other cases the reply has to pass, but even then it can contain a list.

## Hidden list

A paragraph whose sentences could stand in any order has no mark, so the test does not find it. It is a list all the same, and the agent writes it again, too. To notice it, somebody has to understand the sentences.

## Reader

So the meaning is left to a [reader](/language/reader). The test sees only the marks. Whether the reply really says what has come of the task, only somebody who reads it can tell.
