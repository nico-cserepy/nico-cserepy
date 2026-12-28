Prey is an [enemy](/game/enemy) in a [game](/game) that the [hero](/game/hero) can attack and that is alone, of ordinary strength, not above the hero's level and at most two levels below it.

# Dictionary

In the dictionary, prey is first of all [an animal that a predator takes as food](https://www.merriam-webster.com/dictionary/prey). It can also be [a quarry or a victim](https://en.wiktionary.org/wiki/prey). A quarry is what somebody hunts, and a victim is somebody who is harmed. The first sense is the nearest one here, but the hero wants experience and not food.

## Neighbor

*Target* is a neighbor of the word. A target is whatever somebody aims at. A hero can aim at any enemy, even at one that is not prey.

# Etymology

*Prey* goes back to the Latin [*praeda*](https://en.wiktionary.org/wiki/prey#Etymology_1), which meant *booty*, the things that somebody takes from others by force.

# Usage

Other people use the word for animals, and there it has nothing to do with a game.

## Zoology

In zoology, prey is the animal that a [predator](https://en.wikipedia.org/wiki/Predation) kills and eats. This is another meaning, because a predator lives on its prey and does not collect experience points.

## Birds

A [bird of prey](https://en.wikipedia.org/wiki/Bird_of_prey), also called a raptor, is a bird that hunts other animals. Here the word is part of the hunter's name, although the bird itself is not the prey.

## Foraging

Foraging is the search for food. [Optimal foraging theory](https://en.wikipedia.org/wiki/Optimal_foraging_theory) compares the energy that an animal gains with the time that this takes. The hunt below is calculated in a similar way, but with experience in place of energy.

# Choice

```rust
able && alone && ordinary && safe && rich
```

The line says whether an enemy is prey. The sign `&&` means “and”, so all five words need a yes, and a single no is enough to rule the enemy out.

## Hero

The hero in the example is a mage, who casts spells, and the enemy is a wolf. The mage is [leveling](/game/leveling), which means fighting one opponent after another to reach the next level.

## Before

The mage makes the choice before the first blow. Afterwards the [fight](/game/fight) has already begun.

## Able

`able` says whether the mage can attack the wolf at all.

# Alone

```rust
company == 0.0
```

`company` is the number of other enemies that would join the fight. The sign `==` asks whether two numbers are equal, so the wolf is alone if nobody else would come.

## Aggro

Some enemies attack as soon as they notice the hero. This is called aggro. If the mage goes to the wolf and another enemy notices it, the mage has to fight both.

## Pack

A pack is a group of enemies that belong together. If the mage attacks one wolf of a pack, that wolf can call the others.

# Ordinary

```rust
elite == 0.0
```

`elite` is a number that is zero for an ordinary enemy. An elite is an enemy that is stronger than the ordinary ones, and a boss is one, too. Neither is prey, even if its level would fit.

# Level

The level in the lines below is the hero's, here the mage's.

# Danger

The danger is the level of the enemy, here the wolf's. It is only this one number and does not say how the fight will end.

# Safe

```rust
danger <= level
```

The sign `<=` means “at most”. So a wolf on the mage's own level is still safe, and a wolf one level higher is not.

## Higher enemy

Against an enemy of a higher level, the mage misses more often. A spell that misses does no damage.

# Rich

```rust
danger >= minimum
```

An enemy of a low level brings only a little experience, so it is not worth the time. The sign `>=` means “at least”, and `minimum` is the lowest level that is still rich.

## Minimum

```rust
level - 2.0
```

The minimum lies two levels below the mage. A wolf two levels lower is still rich, and a wolf three levels lower is not. Together with the limit for `safe`, this leaves three levels: the mage's own and the two below it.

# Hunt

```rust
points / (search + fight + rest + risk)
```

The hunt is everything that one wolf costs the mage in time, from the search to the rest. The line gives its rate, which is how many experience points the mage gets per second. The numbers are invented, as in the text on leveling.

## Points

`points` is the experience that the wolf brings, here 50 points.

## Seconds

`search` is the walk to the wolf, here 9 seconds. `fight` lasts 6 seconds. `rest` is the time until the mage's [health](/game/health) is full again, here 5 seconds. With a `risk` of 0, that makes 20 seconds, so the rate is 2.5 points per second.

## Risk

A defeat costs time, but it does not happen in every fight. `risk` is the number of seconds that defeats cost per fight on average. Against the wolf it is 0.

## Highest rate

If several enemies are prey, the mage takes the one with the highest rate.

## Policy

A [policy](/agents/policy) is a rule that says in advance what to do. The two level limits, for `safe` and for `rich`, are such a rule. The mage does not decide on them anew for each enemy.
