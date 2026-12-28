Health is the number of points that says how much more damage a character in a [game](/game) can take before it is defeated.

# Dictionary

In the dictionary, health is first of all [freedom from disease](https://www.merriam-webster.com/dictionary/health). It can also be [well-being, the condition of somebody, or hit points](https://en.wiktionary.org/wiki/health). Hit points are the points that a character in a game loses when it is hit. Only this last sense is meant here.

## Neighbor

*Armor* is a neighbor of the word. Armor is protection against damage, and health is what the damage takes away.

# Etymology

*Health* goes back to an [Old English word](https://en.wiktionary.org/wiki/health#Etymology_1) that meant *wholeness*, the state in which nothing is missing.

# Usage

Other people use the word as well, and most of them do not mean points.

## Medicine

In medicine, health is a person's [well-being](https://en.wikipedia.org/wiki/Health). This is another meaning, because well-being is not a number that falls with each hit.

## Server

A server is a program that answers requests from other programs. A [health check](https://kubernetes.io/docs/reference/using-api/health-checks) asks whether it is ready to do so. This is another meaning, too: the answer is about readiness and not about damage.

## Games

Many games show health as a [health bar](https://en.wikipedia.org/wiki/Health_(game_terminology)), which gets shorter with every hit. This is the meaning here.

# Points

The [hero](/game/hero) in the example is a mage, who casts spells, and the enemy is a wolf. Each of them has a character sheet, a list of what a character can do, and their health stands there in points. The maximum is the number of points at full health.

## Start

A [fight](/game/fight) does not always start at the maximum. How much health a character has at the start also depends on what the previous fight has left.

# Remainder

```rust
max(0.0, before - damage)
```

The remainder is the health that is left after a hit. `before` is the health before it, here the mage's 20 points. `damage` is what the hit takes away, here 8 points for a bite of the wolf. So the mage has 12 left. The numbers are invented.

`max` takes the larger of two numbers, so the result is never below zero.

# Injury

```rust
full - health
```

The injury is the health that is missing. `full` is the maximum, and `health` is what the character has at the moment. After the bite, the mage has 12 of 20 points, so the injury is 8.

# Recovery

```rust
min(maximum, current + gain)
```

Recovery gives health back. `current` is the health before it, here the 12 points after the bite, and `gain` is what a heal or a rest adds. `min` takes the smaller of two numbers, so the health never rises above the `maximum`. Even if a heal could give more than the missing 8 points, the mage would have 20 afterwards.

## Living only

Only a living character can recover. For one that is already defeated, the line does not count.

# Share

```rust
remainder / maximum
```

The share says what part of the full health is left. After the bite, the `remainder` is 12 and the `maximum` is 20, so the share is 0.6. The maximum has to be greater than zero, because nothing can be divided by zero.

## Log

The log is the record of a fight. It can give health in points or as a fraction, which is the share. The same bite leaves 12 in points and 0.6 as a fraction, so a reader has to know which of the two is meant.

# Defeat

```rust
remainder == 0.0
```

A character is defeated when its remainder is zero. The sign `==` asks whether two numbers are equal. In the example, this happens to the wolf: the last hit comes from a wand, a stick that shoots magic, and leaves it no health.

## Overkill

The last hit can do more damage than the character has health left. The surplus is called overkill. It changes nothing in the result, because health stops at zero.
