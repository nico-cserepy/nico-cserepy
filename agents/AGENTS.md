An `AGENTS.md` is a file that tells agents what they need to know for their work in its folder, and it is valid only after their [principal](/agents/principal) has read it.

# Etymology

The word in the name of the file is *agent*. It goes back to the Latin [*agere*](https://en.wiktionary.org/wiki/agent), which means *to do*. In the sixteenth century, an agent could be a [deputy](https://www.etymonline.com/word/agent), somebody who acts for a principal.

# Dictionary

In the dictionary, an agent can be [somebody who acts for another](https://www.merriam-webster.com/dictionary/agent). It can also be a [program that does something for a human](https://en.wiktionary.org/wiki/agent). Both senses are meant here. The word can also stand for a spy or for the cause of an effect, and these two are not meant.

The first sentence of this text says what an `AGENTS.md` is here. The file belongs to a folder and is made for the agents that work there. That it has been written is not enough: the principal has to read it before it is valid.

# Usage

Other people write files for agents, too, but such a file does not have the same name and the same reach everywhere.

## AGENTS.md

The website `agents.md` calls the file a [README for agents](https://agents.md). A README is a file that introduces a project to its readers. The form of an `AGENTS.md` is free, and [many projects](https://agents.md) have one.

## Codex

Codex is an agent that works on programs. It reads the file in [every folder on the way down](https://learn.chatgpt.com/docs/agent-configuration/agents-md) to the place where it works. If two files disagree, the nearest one wins.

## Claude Code

Claude Code is another agent of this kind. It has [a file of its own](https://code.claude.com/docs/en/memory), called `CLAUDE.md`, where others have an `AGENTS.md`.

## This dictionary

In this dictionary, each folder stands for one word, and its `AGENTS.md` explains the word. The text is written from the names in the folder, so the folder comes before the text.

# Folder

The path of a folder says where the word has its place. The example is `game/interrupt`. An [interrupt](/game/interrupt) is an action in a [game](/game) with which a [hero](/game/hero) stops the [spell](/game/spell) of an [enemy](/game/enemy).

## Explaining word

The folders inside `game/interrupt` are words that explain the interrupt. Three of them are `kick`, `button` and `lockout`. A kick is one kind of interrupt, and the hero presses a button for it. The lockout is the time afterwards in which the enemy cannot use spells of the same kind.

## Text above

The folder `lockout` has no text of its own, so the text above it explains the word. This is the text of `game/interrupt`. It also explains `way-out`, which lies inside `lockout` and stands for what the enemy can still do.

## Own text

A folder inside another one can also have a text of its own. Then the text above has no heading for it.

## README

GitHub is a website for projects, and it shows the README on the page of a folder. Here the README is no text of its own but only a link to the `AGENTS.md`. So there is one text for each folder, but a word can have more than one folder.

# Scope

The [scope](/language/scope) is the area in which a word has one meaning. In `game/interrupt`, an interrupt stops a spell. In `computer/interrupt`, it would be a pause of the [processor](/computer/processor), the part that carries out the instructions.

## Nearest folder

An agent that meets the word in a text takes the nearest folder whose meaning fits. It looks first beside the text, then further up, and then in any other place. If there is no folder, the word has its ordinary sense.

## Second folder

A word gets a second folder only for a second meaning. Which meaning a folder has can be seen from the names inside it.

# Name

A [name](/language/name) is a noun in small letters. If it consists of two nouns, a hyphen joins them, as in `earth-shock`, which is a spell.

## Last word

The last word of a path stands for something that one can see, count or do. `pillar` is such a word, because a hero can see a pillar and step behind it. It is better than `protection`, which leaves open what the hero should look for.

## Empty file

The last word is an empty file, and no further word comes after it. It cannot be a folder, because [Git](/git), the program that records the versions, does not keep empty folders. Since the file is empty, everything that the text should say has to be in the names.

# Expression

The principal says in their own words what they want. The agent turns this wish into a changed name. What has no name does not get into the text.

## Conversation

The reason for a wish stays in the conversation, and so does every private detail. Only the wish itself leads to a name, and others may already have proposed something about the same word.

# Round

Before the agent sets the names, it makes a round through all the pull requests. A pull request shows a [proposal](/agents/proposal) on GitHub, which is a text that the principal can accept or refuse.

## Closed proposal

A proposal that was closed without being accepted counts as given up. The open ones still matter for the new names.

## One copy

All the open proposals are put together in one copy. There the agent can read them side by side and notice when two of them do not agree.

## Contradiction

If two texts contradict each other, the principal decides between them, and the newer text is changed. Such a decision settles what a word means here. It does not settle whether a fact about the world is true.

# Source

A fact from outside cannot be calculated, so it needs a source. The agent reads the source before the writer begins.

## Address

The address of the source stands among the names and becomes a link in the text. One example is `warcraft.wiki.gg/wiki/Interrupt`. It supports the fact that an interrupt [locks out a school](https://warcraft.wiki.gg/wiki/Interrupt), which is a group of spells.

## Data file

The address of a data file contains a [hash](/git/hash), a number that is calculated from the content. With it, everybody can check that the content is still the same. Other numbers follow from what is already known, and they need a calculation instead of a source.

# Statement

A [statement](/language/statement) is a line in the programming language Rust that gives a word its value.

## Rust

```rust
progress + lockout
```

This line gives the time that an enemy loses through an interrupt. `progress` is the time that the enemy has already spent on the spell, and `lockout` is the wait after the interrupt.

## Number

A number alone is a line of Rust, too. For a lockout of five seconds, the name is `5.0`.

## Example

With a progress of 2.9 seconds and a lockout of 5.0 seconds, the lost time is 7.9 seconds. This result gets no file, because the line calculates it.

## Sign

In the name of a file, a wide sign such as `＊` takes the place of an ordinary one. In the text, the line stands in a `rust` block and has the ordinary sign `*` again. This change is made by whoever turns the names into a text.

# Writer

The writer is an agent that writes the text from the names. It sees all the folders, including those from open proposals, but it does not know the conversation.

## Missing name

If a name is missing, the fact is missing in the text as well. The writer cannot know that somebody wanted it.

## Unclear name

If a name is unclear, the writer puts it on a list for the agent that asked for the text. From the other names it makes the text.

# Text

The text begins with a definition and continues as one narrative.

## First sentence

The first sentence is the definition. With it, a reader can answer yes or no when asked whether something is meant by the word. It consists of easy words. A term of our own, such as *principal*, may stand in it if this dictionary explains it.

## Heading

Each folder that lies directly in the folder of the word gives the text a heading with its name. Only a folder with a text of its own gets none.

## Order

Each section answers the question to which the last one has led, and its end leads to the next question. So the headings stand in the order in which a reader needs them.

## Paragraph

A paragraph has at most sixty words.

## Example

The example is the typical case and belongs to the same topic as the word. For the interrupt, it is a hero and an enemy. It is told in general terms, as in a dictionary entry. If it is a word of this dictionary, its folder has to exist.

The words that the principal used in the conversation do not become an example. All this holds for the whole text, but its beginning also has a fixed form.

# Entry

Every word has the three names `etymology`, `dictionary` and `usage`. Their headings stand in this order directly after the first sentence.

## Origin

“Etymology” says where the word comes from.

## Chosen sense

“Dictionary” gives the ordinary senses of the word and says which of them is chosen here.

## Other people

“Usage” shows with three examples how other people use the word. Each example comes from a different field and has a link. If somebody means something else by the word, the text mentions it.

## Meaning for agents

After these three, the text says what the word means for agents. In all its parts, it needs other words and facts that are explained elsewhere.

# Link

A [link](/web/link) leads from the text to another page, either in this dictionary or outside it.

## Own page

A word that has a page here gets a link where it is used for the first time. For the principal, it is `[principal](/agents/principal)`. The address is a slash followed by the path of the folder. A relative path, such as `../principal`, is not used.

## Address

Every outside address among the names gets a link, too. The link lies on the words that the source supports, so it is clear what can be checked there.

# Reader

The principal is the [reader](/language/reader) who decides about the text. They read all of it before the merge, the step with which they accept it.

## Wish

If the principal wants something to be different, they say so in their own words. They do not have to look for a name.

## Correction

Nobody corrects the text by hand. The agent changes a name, and a new writer writes the text again.
