Aggro is the attention of an [enemy](/game/enemy) in a [game](/game) that has noticed the [hero](/game/hero) and therefore attacks.

# Dictionary

In the dictionary, aggro can be [trouble, a threat or the attention of an enemy](https://en.wiktionary.org/wiki/aggro). In British English, it is also [behavior that provokes others](https://www.merriam-webster.com/dictionary/aggro). Only the attention of an enemy is meant here.

## Neighbor

*Pull* is a neighbor of the word. The pull is something that the hero does, and aggro is the attention that the enemy then gives.

# Etymology

*Aggro* is a [shortening of *aggravation*](https://en.wiktionary.org/wiki/aggro#Etymology), and the word *aggressive* has influenced it.

# Usage

Other people use the word as well, and not all of them mean the attention of an enemy.

## Group

When people play in a group, aggro is the [hostile attention](https://en.wikipedia.org/wiki/Glossary_of_video_game_terms) of an enemy. This is the meaning here, too, although the example has only one hero.

## Cards

In the card game Magic: The Gathering, aggro is a kind of deck that [attacks early](https://en.wikipedia.org/wiki/Magic%3A_The_Gathering_deck_types). This is another meaning, because it describes how a player plays and not what an enemy notices.

## Approach

Players of World of Warcraft use the word when they talk about the [attack radius](https://us.forums.blizzard.com/en/wow/t/mob-aggro-proximity/177453). This is the distance at which an enemy attacks somebody who comes closer. It belongs to the meaning here, and the line under “Notice” uses it.

# Approach

The hero in the example is a mage, who casts spells, and the enemy is a hostile wolf. At first they are far apart. Then one of them comes closer, and it can be either side: a step of the wolf counts as much as a step of the mage.

## Peaceful animal

Not every animal is hostile. A peaceful one does not attack, even if the mage walks right up to it.

# Notice

```rust
hostile && distance <= radius
```

The wolf notices the mage when this line is true. `hostile` means that it attacks on sight. `distance` is how far apart the two are, and `radius` is the distance from which this enemy attacks. The sign `&&` means “and”, so both parts have to be true.

## Boundary

The boundary is included, because `<=` means “at most”. If the mage stands exactly as far away as the radius, the wolf notices the mage.

## Shortening

The radius can become shorter. Then the mage can come closer before the wolf notices anything. The wolf's blow does not change with it.

# Pull

The mage can also attract the wolf's attention from farther away. The first shot then comes from beyond the radius, where the wolf would not have noticed the mage by itself. So the [fight](/game/fight) begins with an action of the hero and not with a step that came too close.

# Patrol

A patrol is another enemy that roams along a route while the mage is busy with the wolf. Its distance from the mage changes on the way. So the line under “Notice” has to be checked again and again, and a no can become a yes.

## Pack

An enemy that belongs to a pack can be called by the others. Then it comes even though it has not seen the mage itself.

# Chance

```rust
1.0 - unseen
```

The chance says how likely it is that the other enemy sees the mage at least once during the fight. It is a number between 0, which means never, and 1, which means certainly. `unseen` is the chance that this does not happen at all.

## Unseen

```rust
previous * miss
```

The fight is divided into stops, and this line is calculated once for each. `previous` is the result from the earlier stops. Before the first stop it is 1, because nobody can have seen the mage yet. After the last stop, the result holds for the whole fight.

The chances may be multiplied only if the stops are independent. This means that what happens at one stop does not change the chance at another.

## Miss

```rust
1.0 - inside
```

`inside` is the chance that the other enemy sees the mage at one stop, because the mage is inside its radius. The miss is the opposite, the chance that it does not see the mage there. If `inside` is 0 at a stop, the miss is 1, and `unseen` stays as it was.
