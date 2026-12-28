Damage is the number of points of [health](/game/health) that a character in a [game](/game) loses through an attack.

# Dictionary

In the dictionary, damage is [harm](https://en.wiktionary.org/wiki/damage), and this is the sense meant here. In a game, the harm is counted in points. The plural, *damages*, can also mean [compensation](https://dictionary.cambridge.org/dictionary/english/damage), which is money that somebody gets for a harm. This other sense is not meant.

# Etymology

*Damage* came [through French from Latin](https://en.wiktionary.org/wiki/damage). The Latin word behind it meant *loss*.

# Usage

Other people use the word as well, and not all of them mean a loss of health.

## Law

In law, [damages](https://en.wikipedia.org/wiki/Damages) are a compensation for a harm. This is another meaning, because the money makes up for the harm and is not the harm itself.

## Biology

In biology, a break in the DNA is a kind of [DNA damage](https://en.wikipedia.org/wiki/DNA_damage_(naturally_occurring)). This is harm, too, but nobody counts it in points of health. So it is another meaning.

## Game

In [video games](https://en.wikipedia.org/wiki/Glossary_of_video_game_terms), damage takes away health. A poison, for example, does this. This is the meaning here.

# Health

```rust
min(hit, remaining)
```

The example is a [fight](/game/fight) with invented numbers. The [hero](/game/hero) is a mage, who casts spells, and the [enemy](/game/enemy) is a wolf. `hit` is the strength of the hit, here 10 points for a frost spell. `remaining` is the health that the wolf has before it, here 30. `min` takes the smaller number, so the damage is 10.

## Shield

A shield can catch a part of the hit. Then only the remainder counts as `hit`.

## Overkill

If the hit is stronger than the remaining health, the excess is called overkill. It is not damage, because there is no health left that it could take. If the wolf had only 4 points left, the frost spell would do 4 damage, and the other 6 points would be overkill.

## Both sides

The line is the same for the hero and the enemy. Both have the same kind of character sheet, which is a list of what a character can do.

# Estimate

```rust
(blunt + burn + soft) * land
```

The estimate says in advance how much damage a spell does on average. `blunt` is the direct damage, `burn` is the damage in ticks, and `soft` is the indirect damage. `land` is the chance that the spell hits. For the frost spell, `blunt` is 10, `burn` and `soft` are 0, and `land` is 1. So the estimate is 10.

## Blunt

```rust
(hit + lift) * pierce
```

Blunt damage comes directly from the hit, and armor can make it smaller. `hit` is again the 10 points of the frost spell. `lift` is what extra power adds to it, here 0. `pierce` is the share that gets past the armor, here 1. So the blunt damage is 10.

## Pierce

```rust
max(through, magical)
```

`through` is the share of a hit that the armor lets pass. `magical` is 1 for frost, because armor does not hold back this spell. `max` takes the larger number, so the pierce is 1, whatever armor the wolf has.

## Burn

Burn is damage that comes in ticks, which are small portions one after another. Only the ticks within the lifetime count, and the lifetime is how long the enemy still lasts. The frost spell has no burn.

## Soft

Soft damage is what a spell brings about indirectly. The spell can make extra blows possible, or it can take away some of the enemy's armor, so that other hits do more damage. The frost spell does neither.

## Land

```rust
1.0 - miss / 100.0
```

The land is the hit chance. `miss` says in percent how often the spell misses, here 0, so the land is 1. If 5 of 100 frost spells missed, the land would be 0.95 and the estimate 9.5.

# Log

The log is the record of the fight. For each hit it says who the caster was, who the target was and which fight it belongs to. The estimate is a [prediction](/agents/prediction), and the log shows what really happened, so the two can be compared.

## Spell number

```rust
number == source
```

This line says whether a hit in the log comes from a certain spell. `number` is the number of that spell, and `source` is the spell number that the log gives for the hit. The sign `==` asks whether the two are equal. The name is not enough, because two spells can have the same name and different numbers.

## Frost spell

The estimate of 10 is only about the frost spell. The mage also strikes the wolf a blow and shoots at it with a wand, a stick that shoots magic. Both are left out of the comparison. Each hit of the frost spell is counted once.

# Rate

```rust
total / span
```

The rate is the damage per second. `total` is the mage's damage in the whole fight, here 30: 10 from the frost spell, 5 from the blow and 15 from the wand. `span` is how many seconds the fight lasts, here 6. So the rate is 5 points per second.

# Credit

The credit says which damage is counted for which spell. The log counts only the direct hits of a spell and its ticks. The forecast, which is the estimate from above, also counts the indirect gain.

## Armor loss

A spell can take away some of the enemy's armor, and then the later blows do more damage. The forecast counts this gain for the spell. In the log it is a part of the blows.

## Double count

The indirect gain must not be added to the damage in the log. The blows there already contain it, so the same damage would be counted twice.
