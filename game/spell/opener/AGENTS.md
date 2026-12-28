An opener is the first [spell](/game/spell) with which a [hero](/game/hero) or an [enemy](/game/enemy) in a [game](/game) attacks in a [fight](/game/fight).

# Dictionary

In the dictionary, an opener is [the first in a series of things](https://dictionary.cambridge.org/dictionary/english/opener), and this is the sense chosen here. The series is the spells of a fight. An opener can also be [a tool that opens something, or the player who starts the betting](https://en.wiktionary.org/wiki/opener) in a card game. These two senses are not meant.

# Etymology

*Opener* is made up of [*open* and the suffix *-er*](https://en.wiktionary.org/wiki/opener). A suffix is an ending that makes a new word out of another. *Open* goes back to Old English.

# Usage

Other people use the word as well, and none of them means a spell.

## Concert

At a concert, the opener is the [opening act](https://en.wikipedia.org/wiki/Opening_act), which plays before the main act and supports it. This is another meaning, but here, too, the opener comes first.

## Baseball

In baseball, an opener is a [pitcher](https://en.wikipedia.org/wiki/Opener_(baseball)), a player who throws the ball to the batter. The opener begins the game and is soon replaced. This is another meaning, because the word stands for a person and not for an action.

## Bottle

A [bottle opener](https://en.wikipedia.org/wiki/Bottle_opener) is a tool that works as a lever and lifts the cap off a bottle. This is another meaning, because nothing comes first here.

# First spell

The first move of a fight can be any action, even a step. An opener is always an attack.

## Hero and enemy

The hero and the enemy have the same kind of character sheet, the list of what a character can do. So the enemy can have an opener just as well as the hero.

## Pull

A pull lures an enemy to the hero. An opener can be a pull, and it does damage at the same time.

## Rogue

A rogue can open from stealth, which means that the enemy does not notice the rogue. Such an opener is an ambush. It counts as a spell here, even if there is no magic in it.

# Approach

```rust
snipe && calm
```

The example is a hero who wants to attack an enemy from a distance. The hero begins with a slow spell if this line is true. The sign `&&` means “and”, so both parts have to be true.

## Snipe

```rust
able && far
```

`able` means that the spell is ready and the enemy is within its range. `far` means that the enemy is too far away to strike the hero.

## Calm

```rust
foes == 0.0
```

`foes` is the number of enemies that are already attacking the hero. The sign `==` asks whether two numbers are equal. So it is calm if there is no attacker.

## Strongest spell

The strongest spell comes first. It is often slow, which means that its [cast](/game/cast) takes a long time. Later in the fight, a hit on the hero can move the end of the cast to a later time. This is called pushback. Before the fight there is no attacker who could cause it.

# Wolf

A wolf is a typical enemy that has to come close before it can strike. It stands still until the first hit, so the hero can finish the opener in peace. If the opener is a frost spell, the chase begins only afterwards.

# Chase

```rust
cast * speed < gap
```

In a chase, the enemy is already moving towards the hero. Then this line is the alternative to the one under “Approach”. It is true if the hero can finish a spell before the enemy is close enough to strike. `cast` is the cast time of the spell, and `speed` is how fast the enemy runs.

## Gap

```rust
distance - reach
```

The gap is the way that the enemy still has to run. `distance` is how far apart the two are, and `reach` is how far the enemy's blow reaches. With a distance of 12 yards and a reach of 3 yards, the gap is 9 yards.

## Result

A frost spell has a cast time of 2.0 seconds, and the enemy runs 6 yards per second. During the cast, it could run 12 yards, which is more than the gap of 9. So the line is false, and the hero does not start the spell.

## Tie

The sign `<` means “less than”. If the enemy arrives exactly at the end of the cast, the line is false, too.

# Loner

```rust
helpers == 0.0 && foes == 0.0
```

A loner is an enemy that the hero can fight alone. `helpers` is the number of enemies nearby that would come if it called them, as in a [pack](/game/pack). `foes` is again the number of enemies in the current fight. Both have to be zero.

## Group

If the enemy belongs to a group, the hero holds the opener back. The [principal](/agents/principal), for whom the agent acts, decides what happens next. Even the weakest enemy of a group is not a loner if the others would help it.

## Patrol

A patrol is an enemy that walks along a route, so it can come near at any time. For this reason, the last check takes place immediately before the opener.

# Companion

A companion fights on the hero's side. It can be a pet, which is a tame animal, as with a [hunter](/game/hunter). Then the first hit can come from the pet and not from the hero.

## Chosen target

The opener should hit only the chosen target. An area spell harms everyone in one place, so it is a danger here: it can also hit enemies that the hero did not want to fight.
