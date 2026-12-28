Damage is the [health](/game/health) that a character in a [game](/game) loses through an attack.

# Etymology

*Damage* came into English [from French](https://en.wiktionary.org/wiki/damage). It goes back to the Latin [*damnum*](https://en.wiktionary.org/wiki/damnum#Latin), which meant *loss*.

# Dictionary

In the dictionary, damage is [harm](https://en.wiktionary.org/wiki/damage). This is the sense meant here, and the harm is the loss of health. The plural *damages* can also mean [compensation](https://dictionary.cambridge.org/dictionary/english/damage), the money that somebody gets for a harm. This sense is not meant.

# Usage

Other people use the word in both senses, and even where they mean harm, it need not be a loss of health.

## Law

In law, [damages](https://en.wikipedia.org/wiki/Damages) are a compensation. This is the other sense, because the compensation is not the harm itself.

## Biology

In biology, [DNA damage](https://en.wikipedia.org/wiki/DNA_damage_(naturally_occurring)) can be a break in the DNA, the substance that carries the genes. This is harm, but no character in a game loses health through it.

## Game

In video games, a [poison](https://en.wikipedia.org/wiki/Glossary_of_video_game_terms) can do damage to the health of a character. This is the meaning here.

# Health

```rust
min(hit, remaining)
```

The line says how much health a hit really takes away. In the example, a [hero](/game/hero) [casts](/game/cast) a frost [spell](/game/spell) at an [enemy](/game/enemy), here a wolf.

`hit` is the strength of the hit, here 10 points. `remaining` is the health that the wolf still has, here 30 points. `min` takes the smaller of two numbers, so the damage is 10 points.

## Overkill

If the hit is larger than the remaining health, the excess is called overkill. It is not damage, because nobody can lose more health than they have.

## Shield

A shield takes a part of the hit in place of the character. Then `hit` is only the remainder that gets through the shield.

## Both sides

The hero and the enemy have the same kind of character sheet, the list of what a character can do. So the line also holds when the enemy hits the hero. For both, it starts from a hit whose strength is already known.

# Estimate

```rust
(blunt + burn + soft) * land
```

The estimate says beforehand how much damage a spell is expected to do. It adds up three kinds of damage and multiplies the sum by `land`, the chance that the spell hits.

## Blunt

```rust
(hit + lift) * pierce
```

`blunt` is the direct damage that is left after the [armor](/game/armor). `hit` is again the 10 points of the frost spell. `lift` is what extra power adds to them, here 0. `pierce` is the part that gets past the armor.

## Pierce

```rust
max(through, magical)
```

`through` is the part of a blow that the armor lets pass. `magical` is 1.0 for a frost spell, because the spell bypasses the armor. `max` takes the larger of two numbers, so `pierce` is 1.0. All 10 points get through.

## Burn

`burn` is the damage that comes afterwards in ticks, which are small portions. How many ticks there are depends on the lifetime of the target, the time that it still has to live. A spell that works in this way is called a [dot](/game/spell/dot). The frost spell has no ticks, so its `burn` is 0.

## Soft

A spell can also take armor away from the target. `soft` is the extra damage that blows do because of this armor loss. The frost spell takes no armor away, so its `soft` is 0.

## Land

```rust
1.0 - miss / 100.0
```

`miss` is the chance, in percent, that the spell misses. Here it is 0, so `land` is 1.0, and the spell is certain to hit.

## Frost spell

With a `blunt` of 10, a `burn` of 0, a `soft` of 0 and a `land` of 1.0, the estimate for the frost spell is 10 points. What the spell really does is seen only in the [fight](/game/fight).

# Log

The log is the record of the fight. It holds each hit once, together with the caster, the target and the fight to which the hit belongs.

## Spell number

```rust
number == source
```

In the game, each spell has a number of its own. `number` belongs to the spell that somebody asks about, and `source` belongs to the spell that the hit came from. The sign `==` asks whether the two are equal. If they are, the hit counts for this spell.

## Same name

Two spells can have the same name and different numbers. So the numbers are compared and not the names.

## Exclusions

For the damage of the frost spell, the hero's blows are excluded. So are the shots from a wand, a stick that shoots magic.

## Comparison

The estimate is a [prediction](/agents/prediction), an expectation that is written down before the outcome is known. Afterwards, it can be compared with the log. But the two do not always attribute the same damage to a spell.

# Credit

The credit is the damage that is attributed to a spell. It holds for one rank of the spell, which is a weaker or stronger version of it, and for one level of the caster.

## Forecast

The forecast is the estimate from before the fight. It also credits the spell with an indirect gain, which is damage that the spell makes possible but does not do itself.

## Direct hits

The log credits the spell only with its own direct hits and its own ticks.

## Armor loss

The difference shows when a spell takes armor away and the later blows do more damage. The forecast credits this extra damage to the spell as `soft`. In the log, it belongs to the blows.

## Double count

If somebody adds the indirect gain to the damage in the log, it is counted twice, because the later blows already contain it. In a correct total, each hit counts once.

# Rate

```rust
total / span
```

The rate is the damage per second. `total` is the damage of the whole fight, here 30 points, and `span` is its length in seconds, here 6. So the rate is 5 points per second.
