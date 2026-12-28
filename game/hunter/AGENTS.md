A hunter is a [hero](/game/hero) in a [game](/game) who shoots with a bow and has a tame animal as a partner in the [fight](/game/fight).

# Dictionary

In the dictionary, a hunter is first of all [a person who hunts game](https://www.merriam-webster.com/dictionary/hunter), which here means wild animals. The word can also stand for [a dog or a horse used in hunting, or for a seeker](https://en.wiktionary.org/wiki/hunter). The person is the nearest sense, but the hunter meant here is a character in a game.

## Near synonym

*Archer* is nearly a synonym. An archer shoots with a bow, too, but the word says nothing about an animal as a partner.

# Etymology

*Hunter* is made up of [*hunt* and the suffix *-er*](https://en.wiktionary.org/wiki/hunter#Etymology). A suffix is an ending that makes a new word out of another.

# Usage

Other people use the word for real hunting, and there nobody controls a character.

## Subsistence

[Hunter-gatherers](https://en.wikipedia.org/wiki/Hunter-gatherer) live from what they hunt and gather. This is another meaning, because they hunt for food and not in a game.

## Falconry

In [falconry](https://en.wikipedia.org/wiki/Falconry), a person hunts with a trained bird. The hunt is real, so this is another meaning, too. But here, as in the game, a person and an animal work together.

## Tracking

A [hunting dog](https://en.wikipedia.org/wiki/Hunting_dog) can follow the track of an animal for the hunter. This is also real hunting. The dog finds the animal, while the partner in the game fights.

# Partners

The hunter and the pet are partners. The hunter is the hero and has the bow. The pet is the tame animal. There is one plan for both, so what one of them does depends on the other.

# Distance

The hunter shoots from a distance. Meanwhile, the pet holds the [enemy](/game/enemy), so that the enemy does not come close to the hunter.

## Blind spot

The hunter's [position](/game/position) matters because the bow has a blind spot. An enemy there is too close for a shot.

# Command

A command tells the pet what to do. The hunter gives it with a button.

## Send

This button sends the pet to the enemy. It has an action ID, which identifies the action that the button carries out.

## Recall

This button calls the pet back to the hunter.

## Check

The check goes through the list of buttons and looks for the one that sends the pet.

## Before the fight

Before the fight, it has to be clear whether the pet is there. If it is absent, nobody can carry out the command.

# Retreat

Both partners can retreat, each for a different reason. The hunter steps back when the enemy approaches. The pet retreats when its [health](/game/health) is low, and for this the hunter uses the recall.

# Loss

The loss is the death of the pet. After it, nobody holds the enemy any more. The hunter can then strike a blow at close range or escape.

## Log

The log is the record of the fight. It keeps two cases apart: either the pet was already absent before the fight, or it died during the fight. In both cases the hunter is alone, but only the second is a loss in this fight.

# Quiver

```rust
bow + ammo
```

The quiver is not the container for the arrows here, but a number: the damage per second that the bow and its ammunition have together. `bow` is the damage per second of the bow, and `ammo` is what the arrow adds to it per second.

# Arrow

```rust
(quiver + shotforce) * draw
```

This line gives the damage of one arrow. `quiver` is the sum from above, and `shotforce` is the damage per second that comes from the hunter's attack power. `draw` is how many seconds there are per shot. It turns the damage per second into the damage of a single shot.

## Before misses

The result is the damage before misses are counted. An arrow that misses the enemy does no damage.

# Onslaught

```rust
blows + maul
```

The onslaught is the damage that both partners do together per second. `blows` is the damage per second that the hunter actually does, and `maul` is the damage per second of the pet. Spells are not included.
