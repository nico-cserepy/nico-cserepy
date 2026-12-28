Health is the number of points that says how much [damage](/game/damage) a character in a [game](/game) can still take.

# Etymology

*Health* goes back to an [Old English word](https://en.wiktionary.org/wiki/hælþ), which comes from an earlier word for *whole*. A body without a wound or a disease can still be called whole, so the old sense is not far from the ordinary one of today.

# Dictionary

In the dictionary, health is first of all [freedom from disease](https://www.merriam-webster.com/dictionary/health). It can also be somebody's [well-being or condition, or the hit points](https://en.wiktionary.org/wiki/health) of a character in a game. Hit points are the points that damage takes away, and only this sense is meant here.

## Neighbor

The nearest word is [*armor*](/game/armor), because both help a character to survive. But armor is a protection and makes a blow smaller. Health is what the rest of the blow takes away. This difference matters only in games, and the word is used in other places, too.

# Usage

Other people use the word as well, and not all of them count health in points.

## Medicine

In medicine, health is a state of [well-being](https://en.wikipedia.org/wiki/Health). This is another meaning, because it belongs to real people, and no single number of points says how well somebody is. Yet the word is not used only for living beings.

## Server

A server is a program that answers requests from other programs. A [health check](https://kubernetes.io/docs/reference/using-api/health-checks) asks whether it is ready for them. This is another meaning, too, because the answer is yes or no, with nothing in between.

## Games

In games, there is much in between. Many of them show health as a [health bar](https://en.wikipedia.org/wiki/Health_(game_terminology)), which gets shorter with every loss. This is the meaning here. The bar is only a picture, and behind it stands a number.

# Points

Health is counted in points. The example is a [fight](/game/fight) between a [hero](/game/hero) and an [enemy](/game/enemy). The hero is a mage, who casts [spells](/game/spell), and the enemy is a wolf. Both have a character sheet, which lists what a character can do, and health stands on both sheets.

## Maximum

The maximum is the number of points that a character has at full health. For the mage it is 20. Nobody can have more than the maximum, but a character can have less, even before the first blow.

## Start

A character starts a fight with the health that it has kept from the previous one. In the example, the mage has lost nothing before and starts with all 20 points. Then the wolf bites.

# Remainder

```rust
max(0.0, before - damage)
```

The remainder is the health that is left after a hit. `before` is the health before it, here the mage's 20 points, and `damage` is what the wolf's bite takes away, here 8. So 12 points are left. The numbers are invented.

`max` takes the larger of two numbers, so the remainder is never below zero. For the mage this changes nothing, but zero is the point at which a fight is decided.

# Defeat

```rust
remainder == 0.0
```

A character is defeated if this line is true. The sign `==` asks whether two numbers are equal. In the example, this happens to the wolf. The last hit comes from the mage's wand, a stick that shoots magic, and it brings the wolf's [death](/game/fight/death). Such a last hit can be stronger than necessary.

## Overkill

The excess of the last hit is called overkill. It is not damage, because there is no health left that it could take. So health stops at zero, and a stronger hit does not make the defeat any greater. The mage is not defeated, but the bite has left a wound.

# Injury

```rust
full - health
```

The injury is the health that is missing. `full` is the maximum, and `health` is what the character has at the moment. With 20 and 12, the mage's injury is 8 points.

The number alone does not show how bad the injury is. For a character with a maximum of 100, 8 points are little. For one with a maximum of 8, they are everything.

# Share

```rust
remainder / maximum
```

The share says how much of the full health is left. With a remainder of 12 and a maximum of 20, the mage's share is 0.6. Full health is 1.0 and defeat is 0.0, so characters with different maximums can be compared. For this, each of them needs a maximum by which the line can divide.

## Positive maximum

The maximum has to be above zero, because no number can be divided by zero. If this is settled, health can be written down in two ways, in points or as a share.

## Log

The log is the record of the fight. It can give health in points or as a fraction, which is the share. The reader has to know which of the two it is. As a fraction, 1.0 means full health. In points, it means that the character is close to defeat.

For the mage, the log says 12 or 0.6 after the bite. This is the state at one moment, and the lost points can come back.

# Recovery

```rust
min(maximum, current + gain)
```

The recovery gives the health that a character has after it gets points back. `maximum` is the full health of 20, and `current` is the 12 points after the bite. `gain` is the number of points that are added, and they can come from two things.

## Gain

One is a [heal](/game/spell/heal), a spell that gives health back. The other is a [rest](/game/rest), a pause in which a character eats or drinks before the next fight. Either can offer more points than are missing.

## Full health

`min` takes the smaller of two numbers, so health never rises above the maximum. The mage is missing 8 points. A gain of 8 brings full health, and a larger one brings no more than that. For somebody who has no points left at all, even a large gain is no help.

## Living only

Only a living character can recover. The wolf is defeated and stays so, whatever the gain. The mage is alive and starts the next fight with the health that the recovery has reached.
