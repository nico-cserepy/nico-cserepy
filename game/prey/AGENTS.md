Prey is an [enemy](/game/enemy) in a [game](/game) that the [hero](/game/hero) chooses before the first blow: the hero can attack it, it is alone and of the ordinary kind, and its level is neither too high nor too low for the hero.

# Etymology

*Prey* goes back to the Latin [*praeda*](https://en.wiktionary.org/wiki/praeda#Latin), which means *booty*, the things that a victor takes away. This leaves open whether the word stands for a thing or for a living being today.

# Dictionary

In the dictionary, prey is first of all [an animal that a predator takes as food](https://www.merriam-webster.com/dictionary/prey). A predator is an animal that eats other animals. Prey can also be [a quarry or a victim](https://en.wiktionary.org/wiki/prey), and a quarry is an animal that is being hunted.

The animal is the nearest sense. But prey here is an enemy in a game, so it need not be an animal, and nobody has to eat it.

## Neighbor

*Target* is a neighbor of the word. A target is whatever somebody aims at, for any reason or none. Prey has been chosen for certain reasons, and outside of games these are different ones.

# Usage

## Zoology

In zoology, prey is what a [predator](https://en.wikipedia.org/wiki/Predation) kills and eats. This is another meaning, because the animal serves as food and does not belong to a game.

## Birds

A [bird of prey](https://en.wikipedia.org/wiki/Bird_of_prey), also called a raptor, is a bird that hunts other animals. Here the word is part of a name, and the bird that has this name is the predator and not the prey.

## Foraging

Foraging is the search for food. A [theory about it](https://en.wikipedia.org/wiki/Optimal_foraging_theory) compares the energy that food brings with the time that it costs. This is still about food, but the hero makes a similar comparison. Before that, the hero has to know which enemies come into question at all.

# Choice

```rust
able && alone && ordinary && safe && rich
```

An enemy is prey if this line is true. Each of the five words stands for a yes or no. The sign `&&` means “and”, so a single no is enough to rule the enemy out.

## Moment

The hero in the example is [leveling](/game/leveling), which means collecting experience until the next level is reached. The choice comes before the first blow, while the hero can still leave the enemy alone.

## Able

`able` says whether the hero can attack the enemy at all. The other four words are about what the hero would have to deal with then, and what it would bring.

# Alone

```rust
company == 0.0
```

`company` is how many other enemies would join the [fight](/game/fight). The sign `==` means “is equal to”, so the enemy is alone only if nobody else would come.

## Company

Other enemies can come for two reasons. One is [aggro](/game/aggro): they have noticed the hero themselves. The other is a [pack](/game/pack), a group of enemies who help each other. There the struck enemy calls the others.

Even if nobody comes, the one enemy may be too strong.

# Ordinary

```rust
elite == 0.0
```

An elite enemy is stronger than an ordinary one, and a boss is elite, too. `elite` is a number, and for an ordinary enemy it is 0. But not all ordinary enemies are equally dangerous.

# Danger

The danger is the level of the enemy, given as a number. By itself, this number does not say whether the enemy is too strong, because that depends on who attacks it.

# Level

The level is the level of the hero. In the lines of this text, `level` always belongs to the hero, and the level of the enemy is called `danger`. So the two can be compared.

# Safe

```rust
danger <= level
```

An enemy is safe if this line is true. The sign `<=` means “at most”, so an enemy on the same level as the hero is still safe.

## Higher enemy

Against an enemy on a higher level, the hero has to expect misses, which are attacks that do not hit. Such an enemy is not safe.

The line sets a limit only at the top. An enemy far below the hero is safe as well, but this does not make it worth the effort.

# Rich

```rust
danger >= minimum
```

An enemy is rich if this line is true. The sign `>=` means “at least”. An enemy on a low level brings little experience, so the line sets a limit at the bottom.

## Minimum

```rust
level - 2.0
```

The minimum is two levels below the hero. Together with the limit at the top, this leaves three levels: the hero's own and the two below it. Several enemies can lie within these limits, and the hero cannot attack all of them first.

# Hunt

```rust
points / (search + fight + rest + risk)
```

The hunt is a number, too: the points of experience that an enemy brings per second. This number is called the rate. `points` is the experience, and the four words in the brackets are times in seconds.

## Times

- `search` is the walk to the enemy.
- `fight` is how long the fight lasts.
- `rest` is the [rest](/game/rest), the pause for recovery.
- `risk` is the time that a defeat is expected to cost.

## Example

The hero is a mage, who casts [spells](/game/spell), and the enemy is a wolf. The wolf brings 50 points. The walk takes 9 seconds, the fight 6 and the rest 5, and the risk is 0. That makes 20 seconds in all, so the rate is 2.5 points per second.

## Highest rate

If there are several enemies to choose from, the hero takes the one with the highest rate.

## Level limits

The limits at the top and at the bottom are a [policy](/agents/policy), a rule that says in advance what to do. So an enemy outside these limits is not prey, even if its rate would be higher.
