A spell is an action in a [game](/game) that a character can repeat and that the game identifies by a number of its own.

# Dictionary

In the dictionary, a spell can be [an enchantment or a period of time](https://en.wiktionary.org/wiki/spell). To spell a word is to name [its letters in the right order](https://dictionary.cambridge.org/dictionary/english/spell). The enchantment, which works by magic, is the nearest sense. But here a spell is a numbered action, whether there is magic in it or not.

# Etymology

*Spell* goes back to the Old English [*spell*](https://en.wiktionary.org/wiki/spell), which meant *story*.

# Usage

Other people use the word in several senses, and none of them needs a number.

## Magic

In magic, a spell is often an [incantation](https://en.wikipedia.org/wiki/Incantation), words that are said or sung for a magical effect. This is another meaning, because here a spell is an action and need not have any words.

## Software

A [spell checker](https://en.wikipedia.org/wiki/Spell_checker) is a program that looks for mistakes in spelling. This is another meaning, because it is about the order of letters.

## Weather

A cold spell is a time of cold weather, also called a [cold wave](https://en.wikipedia.org/wiki/Cold_wave). This is another meaning, too, because it is a period and not an action.

# Number

The game has a list of repeatable actions, and each has a number there. The number is a unique identifier: it stands for one rank of one spell and for nothing else. A rank is a version of a spell that is weaker or stronger than the others.

## Same spell

If two different characters cast the same spell, the number is the same. It belongs to the spell and not to the caster.

## Hero and enemy

The [hero](/game/hero) and the [enemy](/game/enemy) have the same kind of character sheet, the list of what a character can do. So an action of the enemy can be a spell just as well as one of the hero's.

## Ability

An ability is an action that belongs to its owner, the character who can use it. With Evasion, for example, a rogue dodges attacks. This does not look like magic, but it is a spell here, because it has a number.

# Rank

A trainer teaches the hero a stronger rank of a spell. The new rank has its own number, so the old number still means the old rank.

## Earlier rank

The hero can still use an earlier rank. It costs less mana, the power that a mage uses up for spells, and this saving can matter more than the greater strength.

## Enemy

With an enemy, the damage and the cost of a spell depend on the caster's level.

# School

A school is a group of spells, such as fire or frost. It matters after an [interrupt](/game/interrupt), which stops a cast and brings a lockout. During the lockout, the caster cannot use the school of the stopped spell. A spell from another school is still possible.

# Button

```rust
usable && ready && idle && reach
```

The example is a mage with a button for a frost spell. The line says whether the mage can cast the spell now. The sign `&&` means “and”, so all four answers have to be yes.

## Usable

```rust
mana >= cost
```

`mana` is what the mage has, here 40, and `cost` is what the frost spell uses up, here 10. The sign `>=` means “at least”, so there is enough. Other characters pay with energy or rage, which are other kinds of power. The game also has to permit the spell.

## Ready

```rust
wait == 0.0
```

`wait` is how many seconds are left until the spell is possible again. The sign `==` asks whether two numbers are equal. Two waits count here: the cooldown of the spell itself and the global cooldown, which follows a spell and holds for the others, too.

## Idle

```rust
current == 0.0
```

`current` is a flag, a number that only shows whether something is the case. It is zero as long as the button is not active. The button is active while its spell is being cast, while it belongs to a swing, which is a blow with the weapon, or while its action repeats.

## Reach

`reach` is yes if the target is in sight and within range. A spell with no target is the exception, because it needs neither.

# Rotation

A rotation is a [policy](/agents/policy), a rule that says in advance what to do. It says which spell the hero casts next in a [fight](/game/fight). The spells stand in a list by priority. The hero begins at the top and takes the first one that is possible.

## Fixed order

A fixed order is different, because in it the same spells always follow each other in the same way. It fails as soon as there is a delay, since the next spell in the order may then be the wrong one.

## Cooldown

The cooldown starts with the press of the button. If the hero presses late, it also starts late, and the spell comes back later.

## Filler

A filler is a weaker spell. The hero casts it while no stronger one is possible.

## Reserve

The reserve is mana that the hero keeps for a stronger spell. The filler may not use it up.

## Exception

Sometimes the hero holds a spell back although it is possible. This needs a reason, for example that the spell will hit harder a little later.

# Alarm

```rust
observed == chosen
```

An alarm warns the player of a dangerous spell. Its trigger is the cast of an enemy. `observed` is the number of the spell that the enemy is casting, and `chosen` is the number of the dangerous spell. If the two are equal, the alarm goes off.

## Same name

Another spell can have the same name as the dangerous one. So the alarm compares the numbers and not the names.

## Description

An agent that knows only the name looks up the numbers that belong to it and reads the description of each. The description says, for example, what damage the spell does.

## Ambiguity

If several numbers still fit, the agent does not guess. It shows them to the [principal](/agents/principal), for whom it acts, and the principal chooses.

## Key

A key on the keyboard is a separate example and not part of the alarm. A binding connects the key with the number of a spell. Here, too, the number says exactly which spell is meant.
