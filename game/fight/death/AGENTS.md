Death in a fight is the moment when a [hero](/game/hero) or an [enemy](/game/enemy) has no health left.

# Dictionary

In the dictionary, death is the [end of life](https://en.wiktionary.org/wiki/death). This is the sense here, although it is only the life of a character in a [game](/game). The word can also mean the [destruction of something](https://dictionary.cambridge.org/dictionary/english/death), such as a plan or a hope. That sense is not meant.

# Etymology

*Death* goes back to an [Old English word](https://en.wiktionary.org/wiki/death) and is related to *die*.

# Usage

Other people use the word as well, and most of them do not mean a character in a game.

## Registration

When the death of a person is registered, a [death certificate](https://en.wikipedia.org/wiki/Death_certificate) states the cause. This is the ordinary sense, because a real life has ended. The question about the cause is asked here, too.

## Myth

In myths, Death is a [figure](https://en.wikipedia.org/wiki/Death_(personification)), often a skeleton. This is another meaning, because the word stands for somebody and not for a moment.

## Games

In some games, the death of a character is [permanent](https://en.wikipedia.org/wiki/Permadeath), so the player cannot go on with it. This is close to the meaning here. But here a death costs the hero only time.

# Health

```rust
health <= 0.0
```

A character is dead when this line is true. [`health`](/game/health) is the number of points that the character has left, and the sign `<=` means “at most”. In the example, the hero is a mage, who casts [spells](/game/spell), and the enemy is a wolf. The wolf dies from the last shot of a wand, a stick that shoots magic.

## Same sheet

The character sheet lists what somebody in the [fight](/game/fight) can do. The hero and the enemy have the same entries on it, and health is one of them. So the line holds for both.

## Escape

Whoever escapes still has health and survives. The fight is then over without a death, and nobody has been defeated.

## Victor

The victor is the one who is still alive after the other's death. If this is the hero, the death of the enemy brings experience, which counts towards the next level. It can also bring loot, the things that the hero takes from the enemy.

# Cause

The cause is what led to the death. There can be more than one.

## Last blow

The last blow takes the last points of health. But it is only the end of a chain, and what came before it belongs to the cause, too.

## Missed heal

A heal is a spell that gives back health. If the hero misses the moment for it, the next blow can be the last one.

## Add

An add is another enemy who joins a fight that has already begun. It can be the cause even if its own blows are few, because an earlier wound has already taken part of the hero's health.

# Crowd

```rust
attackers > 1.0
```

A crowd is more than one attacker at the same time. `attackers` is how many enemies are attacking the hero. With two wolves, the line is true.

## Pair

Two enemies who are there from the opening of the fight are a pair. The difference from an add is the arrival: the add comes only later.

## Log

The log is the record of the fight. It shows which enemy was the first and which came later. So it also shows whether the crowd was a pair or came about through an add.

# Replay

```rust
late && alone > 0.0 && together <= 0.0
```

A replay calculates a fight again, here once with the first wolf alone and once with both wolves together. If this line is true, the mage died because of the add. `late` means that the second wolf arrived after the beginning. `alone` and `together` are the mage's remaining health in the two calculations. The sign `&&` means “and”.

## Result

Against the first wolf alone, the mage has 12 health left. In the alternative, with both wolves together, 0 is left. The second wolf came late, so all three parts of the line are true. The numbers are invented.

## Same start

Both calculations have the same start and the same [policy](/agents/policy), a rule that says in advance what the mage does. Otherwise the difference could come from something other than the second wolf.

## Limits

A replay is a forecast and not a log. The log says what happened, and the replay only says what would have happened. So it can be wrong, even if the log is right.

# Patrol

A patrol is an enemy, or several, walking along a route. If it comes upon the fight, it becomes an add.

## Position

The hero can avoid the patrol by the choice of the [position](/game/position), the place to stand in the fight. Away from the route, the patrol passes by.

## Escape

If the patrol comes after all, the hero can still escape. This is a question of timing, because an escape that begins too late no longer prevents the death.

# Cost

```rust
chance * penalty
```

This line gives the expected loss, which is how many seconds death costs per fight on average. `chance` is how likely the hero is to die in the fight. `penalty` is the time that one death costs, here 1800 seconds, which is half an hour.

## Bear

Against a bear, the chance is 0.02, so the mage dies in 2 of 100 such fights. The expected loss is 36 seconds.

## Leveling

[Leveling](/game/leveling) is a series of fights for the next level. There the expected loss is added to the time that a fight takes. So an enemy who is quickly defeated can still be the worse choice.
