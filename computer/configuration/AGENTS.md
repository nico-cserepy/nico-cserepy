A configuration says for each part of a thing which state this part has or should have.

# Dictionary

In the dictionary, a configuration can be the [settings](https://en.wiktionary.org/wiki/configuration) of a computer or a program. This is the sense chosen here. It can also be an [arrangement of parts](https://dictionary.cambridge.org/dictionary/english/configuration) or the [act of setting something up](https://en.wiktionary.org/wiki/configuration). These two senses are not meant.

The word with the nearest sense is [*command*](https://en.wiktionary.org/wiki/command). A command says what is to be done, and a configuration says how something is or should be.

# Etymology

*Configuration* goes back to a [Latin word for an arrangement](https://en.wiktionary.org/wiki/configuration).

# Usage

Other people use the word as well, and not all in the same sense.

## Git

The configuration of [Git](/git) consists of [variables](https://git-scm.com/docs/git-config). Each has a name and a value, as a part here has a state. This is the sense chosen here.

## GitHub

On GitHub, a file contains the configuration of a [workflow](https://docs.github.com/en/actions/reference/workflows-and-actions/workflow-syntax), a job that runs by itself. This is the sense chosen here, too.

## Chess

In chess, the configuration of the pieces is their position on the board. A [line of text](https://en.wikipedia.org/wiki/Forsyth%E2%80%93Edwards_Notation) can describe it. This is another sense, the arrangement.

## Chemistry

In chemistry, the configuration of an atom says how its [electrons](https://en.wikipedia.org/wiki/Electron_configuration) are distributed. This is an arrangement as well.

# Setting

The example is an [agent](/agents) that looks after the settings of a computer for its [principal](/agents/principal). A setting consists of a part and its state. Here the part is the access of an [app](/computer/app) to the camera, and the state is on or off.

## Wish

The wish is the configuration that the principal wants. It is a plan, so it can differ from what the computer is like now.

## Machine

The machine is the computer with the configuration that it really has. The agent knows this configuration only from observation. It looks at the settings and does not conclude from the wish what they are.

## Description

“Camera access: off” is a description and no command. It says which state is wanted, but not which steps lead there.

# Difference

```rust
wish.iter().filter(|(part, state)| machine.get(*part) != Some(*state))
```

The difference is everything in the wish that is not yet so on the machine. The line goes through the wish, part by part. `machine.get(*part)` looks up the state of the same part on the machine. The sign `!=` means “is not equal to”, so only the settings that do not match are left.

## Camera access

In the wish, the camera access is off, and on the machine it is on. The two states are not equal, so the line lists the camera access with the wished state, off. This setting concerns a single app. The camera access of another app is another part.

## Extra part

On the machine, the backup is on, which means that the computer makes spare copies of its files. The wish does not mention it, so the line does not list it. Such an extra part is no reason for a removal, and the agent leaves the backup as it is.

## Reverse

If `wish` and `machine` change places, the line asks the reverse question. Then it also lists the backup, because the wish has no state for it. In this way the agent can find the extra parts.

## Absence

A part of the wish can be absent from the machine. Then `machine.get` finds no state. No state is not equal to the wished one, so the line lists this part, too.

## Unobserved part

If the agent has not looked at a part, its state is unknown. This is not the same as absence, but the line cannot tell the two apart, because in both cases `machine` has no state for the part. So the agent has to say which parts it has not observed.

## Rust

In Rust, the result of this line is an iterator, which hands out the settings one after the other. A [statement](/language/statement) gives a word its value, either a number or a yes or no. This line gives neither, so it is an example of a program.

# Approval

An approval is the principal's yes, in their own words and before the change. An [effect](/agents/effect) is a step that needs this yes.

## Permission change

The camera access is a permission. If the agent turns it on or off, it changes a permission, and this is an effect.

## Installation

If an app in the wish is absent from the machine, the agent would have to install it. This is an effect as well.

## Single difference

An approval holds for a single difference. A yes to the change of the camera access is no yes to the change of another setting.

## Mac

On a Mac, the settings show [which apps may use the camera](https://support.apple.com/guide/mac-help/control-access-to-your-camera-mchlf6d108da/mac). So this permission is a part of the computer's configuration.

## Hidden setting

A setting can be hidden from the agent. Then the agent does not guess its state but asks the principal.

## Startup and removal

Before the approval, the agent reports what would start by itself together with the computer and what would be removed. So the principal knows what the yes includes.

## Merge

The merge of a text that contains a wish accepts the text. It does not approve any change on the machine.

# Report

In the report, the agent tells its principal about a change of the configuration.

## Change

The report names the change and says which permission it concerns. In the example, this is the permission of the app to use the camera.

## Undo

The report also names the step that undoes the change. Here this step is to turn the camera access on again.

## Surprise

A change can surprise an outsider, who is somebody other than the principal and the principal's agents. If this is to be expected, the report says so.

# Folder

A configuration can be written down as a folder. Each path then names a part and its state, for example `camera-access/off`.

## Git

Git stores a folder as a tree, which is a list of the names in it. So Git can record a configuration that consists of names alone.

## Commit

A commit is one recorded version of the folder. The commits together are its history, which shows how the configuration was before.

## Diff

The command `git diff` shows the [changes between two versions](https://git-scm.com/docs/git-diff) of the folder. It does not look at the settings of the machine. So even if it shows nothing, the machine can still differ from the wish.

# Workflow

The file of a workflow is a configuration that says when a job runs and what it does.

## Trigger

The trigger is the event that starts the job. The job is automatic, so nobody has to give a command at that moment.

## Command

A workflow can also contain commands, although a configuration is itself a description. A mistake in a command may show only when the job runs, so the warning comes late.

## Untrusted edit

A job can have access to a secret, such as a password. If somebody who is not trusted edits the workflow, the changed job could reveal the secret.

# Game

In a game, a configuration can describe what a character wears.

## Hero

The gear of a [hero](/game/hero) is their configuration. Each place on the hero is a part, and the piece that is worn there is its state.

## Simulation

A simulation calculates a [fight](/game/fight) without anybody playing it. Its configuration can contain a ring that the hero does not own. So the simulation can show what the ring would change, although the hero does not have it.
