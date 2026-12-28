A fight in a [game](/game) is everything that happens between a [hero](/game/hero) and an [enemy](/game/enemy), from the first action of either side against the other until one of them is defeated or escapes.

# Dictionary

In the dictionary, a fight can be a [battle](https://www.merriam-webster.com/dictionary/fight). It can also be [combat or a quarrel](https://en.wiktionary.org/wiki/fight). Here it is combat between characters in a game. A quarrel, in which people only argue, is not meant.

## Neighbor

*Blow* is a neighbor of the word. A blow is a single action, and a fight is the whole exchange.

# Etymology

*Fight* goes back to the Old English [*feoht*](https://en.wiktionary.org/wiki/fight), which meant *combat*.

# Usage

Other people use the word as well, and they do not mean characters in a game.

## Law

In law, [fighting words](https://www.law.cornell.edu/wex/fighting_words) are words that can provoke immediate violence. This is another meaning, because the words come before the violence and are not a fight themselves.

## Physiology

In physiology, the [fight-or-flight response](https://en.wikipedia.org/wiki/Fight-or-flight_response) is how a body gets ready for a danger, either to fight or to flee. This is another meaning, because it is about the body and not about the exchange.

## Boxing

In boxing, a fight is also called a [bout](https://en.wikipedia.org/wiki/Boxing). This comes close to the meaning here, because there are two opponents. But they are people and not characters in a game.

# Wolf

The example is a fight in the game World of Warcraft, in the version called Forever. The hero is a mage, who casts spells, and the enemy is a [young wolf](https://wowcensus.io/forever/npc/young-wolf).

## Neutral

The wolf is [neutral](https://zephras.com/forever/enUS/npc/299), so it does not attack by itself. After the first hit, it chases the mage.

## Life

`life` is the wolf's [health](/game/health), here 42 points. The name appears in several lines below.

## Companions

Both the mage and the wolf are alone here. In other fights, either side can have companions.

# Character sheet

The character sheet lists what somebody in the fight can do. It has the same four entries for both sides:

- Health is how much damage somebody can still take.
- Speed is how fast somebody moves.
- Cast is how long a spell takes.
- Swing is the wait from one blow to the next.

## Behavior

The sheet does not say what somebody will do. The hero follows a [policy](/agents/policy), a rule that says in advance what to do. The wolf follows its habit, the way it always acts.

## Player as opponent

The opponent can also be the character of another player. This player may find a counterplay, an answer to the hero's policy, and then follow a new policy. A wolf does not do this.

# Clock

The clock of a fight starts with the first action, and either side can take it. In a simulation, which is a calculated fight, the first move is the start of a cast.

## Ambush

An ambush is an attack that the other side does not expect. At first it is one-sided, because only the attacker acts. It is already a fight. If the attacked side escapes without an answer, the fight stays one-sided to the end.

## End

The clock stops when one side is defeated or escapes. A side is defeated by its [death](/game/fight/death), when it has no health left. After an escape, both sides are still alive.

## Tick

The simulation moves forward in ticks, which are small steps of time. For each tick, it records the health, the [position](/game/position) and the cooldown. The position is the place where somebody stands. The cooldown is the wait until a spell is possible again.

## Model

The model is simpler than the game in three ways:

- There is no pushback, so a hit does not delay a cast.
- There is no flight, so a spell needs no time to reach its target.
- The impact is instant, so the spell hits at the moment when the cast ends.

# Fireball

Fireball is a [spell](/game/spell) that the mage casts at the wolf. The one in the example is [rank one](https://zephras.com/forever/enUS/spell/133), the first version of the spell. The [cast](/game/cast) takes 1.5 seconds, and the mage has to stand still for it.

## Direct damage

The direct [damage](/game/damage) comes at the moment of the hit. It is at least 16 points and at most 24.

## Burn

After the hit, the target burns and takes more damage in small portions. These are called ticks, too, but they are not the ticks of the clock. The first one comes 2.0 seconds after the hit.

## Shared wait

Fireball shares its cooldown with other spells. So the mage cannot get around this wait by choosing another of these spells.

## Other spells

Fireball does damage, but not every spell does. Another spell can be a [heal](/game/spell/heal), which gives health back.

# Second cast

```rust
life / 2.0
```

This model asks how strong two equal hits have to be to defeat the wolf. The result is called `each`, and here it is 21 points. This is the minimum: two equal hits of 21 are lethal, and two weaker ones are not.

## Remaining

```rust
life - each
```

This line says how much health the wolf has left after the first hit. With 42 and 21, the result is 21. The second hit takes exactly this rest.

## Smaller hits

A Fireball can do less than 21 damage. If both hits do 20, they take 40 points together. The wolf then survives the second hit with 2 points.

## Duration

```rust
cast + cast
```

`cast` is the 1.5 seconds of one Fireball. If the second cast follows the first without a pause, the two take 3.0 seconds.

## Before the burn

The first Fireball hits at second 1.5, so its burn has its first tick at second 3.5. The second one hits at second 3.0. If both hits are strong enough, the wolf is defeated before the burn does any damage.

# Chase

In the chase, the wolf runs towards the mage to get into melee, the short distance at which a blow can hit.

## Step back

The mage can step back. This movement has a start and a stop. In between, the mage cannot cast Fireball, because that needs a standstill.

## Swing

The swing is the time between two blows. A blow itself is possible during a movement, so nobody has to stop for it.

## Wand

The alternative to a blow is a wand, a stick that shoots magic. It works from a distance, but the mage has to stand still for each shot.

# Estimate

```rust
1.0 - harm * lifetime / health
```

The estimate says before the fight what share of the mage's health will be left. `harm` is the damage that the wolf does per second. `lifetime` is how many seconds the wolf lasts, and `health` is the mage's health. A result of 1 means that the mage loses nothing.

## Midpoint

```rust
(minimum + maximum) / 2.0
```

The midpoint lies halfway between the weakest and the strongest direct damage of Fireball. With 16 and 24, it is 20 points. The burn is not included.

## Onslaught

```rust
midpoint / cast
```

The onslaught is the damage that the mage does per second. With 20 points in 1.5 seconds, it is about 13.3.

## Lifetime

```rust
life / onslaught
```

With 42 points of health and this onslaught, the wolf lasts 3.15 seconds. The line treats the damage as if it came evenly. In the fight, it comes in single hits.

## Outside reach

During the chase, the wolf is at first outside its reach and does no damage. The estimate counts `harm` for the whole lifetime all the same. So for this part of the fight it expects too much damage.

## Negative result

A result below zero means defeat. The wolf would then do more damage than the mage has health.

# Score

```rust
total / fights
```

The score says how well a policy does on average. After each fight, the hero has some health remaining, and `total` is the sum of it over all fights with this policy. `fights` is the number of these fights. A higher score means that the hero keeps more health.

## Matched starts

Two policies can be compared fairly only if their fights start alike. The hero, the enemy and the opening, which is the beginning of the fight, have to be the same. Then a difference does not come from the start.

## Repeated trials

Chance plays a part in every fight, for example in how much damage a Fireball does. So each policy is tried many times. A single fight could make the worse policy look better.

# Log

The log is the record of a fight that was really played. It holds the actions and the time of each.

## Prediction

A [prediction](/agents/prediction) says what somebody expects, and it is written down before the fight. The log comes from the fight itself, so the two can be compared.

## Mistake

```rust
real - early
```

The mistake says how wrong the predicted duration was. `real` is the duration on the stopwatch, and `early` is the estimate from before the fight. If the result is above zero, the fight took longer than expected. If it is below zero, the fight was shorter.

## Simulation

A simulation is not a log, because nobody has played the fight. A graphics card, the part of a computer that otherwise calculates pictures, can simulate many fights at the same time.
