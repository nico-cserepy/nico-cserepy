A dot is a [spell](/game/spell) in a [game](/game) that leaves a wound on its target, and the wound does [damage](/game/damage) in portions over a period of time.

# Dictionary

In the dictionary, a dot is a [small round mark](https://en.wiktionary.org/wiki/dot). It is also the [point in an internet address](https://dictionary.cambridge.org/dictionary/english/dot). These two senses are not meant. Here the word stands for [damage over time](https://en.wiktionary.org/wiki/DOT).

# Etymology

*Dot*, the mark, goes back to an [Old English word](https://en.wiktionary.org/wiki/dot) for a *point*. The word in games has another origin. It is made of the [initials](https://en.wikipedia.org/wiki/Glossary_of_video_game_terms) of *damage over time*.

# Usage

Other people use the word in several senses, and only one of these three is the sense meant here.

## Telegraph

In [Morse code](https://en.wikipedia.org/wiki/Morse_code), which was made for the telegraph, a dot is the short signal. This is another meaning, because a signal does no damage.

## Punctuation

The dot at the end of a sentence is called a [full stop](https://en.wikipedia.org/wiki/Full_stop). This is another meaning, too, because it is a mark in a text.

## Games

In video games, the initials stand for [damage over time](https://en.wikipedia.org/wiki/Glossary_of_video_game_terms). This is the meaning here.

# Wound

The example is a [fight](/game/fight) between a [hero](/game/hero) and an [enemy](/game/enemy), and its numbers are invented. The hero casts a dot, and it leaves a wound on the enemy. The wound can be a bleed, a poison or a fire.

## Direct hit

A direct hit does all its damage at once. The damage of a dot comes little by little. This is the difference between the two.

## Mana

Mana is the power that spells use up. The hero pays it in advance, so all of it is spent before the wound has done any damage.

## Movement

The wound works without any further action. Meanwhile, the hero can move and cast other spells.

## Alternative

The alternative to a dot is another spell, which the hero could cast instead.

## Hero and enemy

Both have the same kind of character sheet, the list of what a character can do. So an enemy can also cast a dot on the hero, and the same lines apply.

# Lifetime

```rust
life / onslaught
```

The lifetime is how many seconds the enemy will still last. `life` is the [health](/game/health) that the enemy has when the hero casts the dot, here 30 points. `onslaught` is the hero's damage per second, here 5. So the lifetime is 6 seconds.

## Baseline

The onslaught is the damage per second without the dot. It is the baseline that the dot is compared with, so the dot's own damage is not included.

## Forecast

The lifetime is a forecast, and it is calculated in a single pass. The dot will shorten the life of the enemy, but the calculation is not repeated with the shorter time.

## Late cast

The hero can also cast the dot late in the fight, when the enemy has only 15 points of health left. Then the lifetime is 3 seconds.

# Stay

```rust
min(lasts, lifetime)
```

The stay is how many seconds the wound works on the enemy. `lasts` is the full duration of the dot, here 9 seconds, and `lifetime` is 6 seconds. `min` takes the smaller number, so the stay is 6 seconds.

## Death

The wound ends with the death of the target. Whatever damage has not come by then is lost.

# Ticks

```rust
stay / period
```

A tick is one portion of the damage. `period` is how many seconds pass from one tick to the next, here 4. With a stay of 6 seconds, that makes 1.5 ticks.

## Average

The number of ticks is an average, so it can have a fraction. In a single fight, there is no half tick.

## Log

The log is the record of a played fight, and it holds only whole ticks. The first tick comes one period after the cast, here after 4 seconds. If the enemy lasts 6 seconds after an early cast, the log shows one whole tick. If it lasts 3 seconds after a late cast, the log shows none.

# Burn

```rust
tick * ticks
```

The burn is the damage that the dot is expected to do. `tick` is the damage of one tick, here 8 points, and `ticks` is 1.5. So the burn is 12 points.

## Estimate

The burn is an estimate. It treats the damage as steady, as if every second of the stay brought the same amount. The log of a single fight can differ from it, because there the damage comes in whole ticks.

## Unequal ticks

The line is right only if all ticks are equal. If they are unequal, the damage of each tick is added individually.

# Gain

```rust
(burn - lost) / onslaught
```

The gain is how many seconds sooner the enemy is defeated because of the dot. `lost` is the weapon damage that the hero misses by casting it, here 2 points. That leaves 10 of the 12 points. With an `onslaught` of 5 points per second, the gain is 2 seconds.

## Meal

After the fight, the hero may need a meal to get back health. The gain treats this meal as unchanged, so it counts only the seconds in the fight.

# Button

```rust
upkeep && pays
```

The line says whether the hero should press the button for the dot now. The sign `&&` means “and”, so both answers have to be yes.

## Upkeep

```rust
able && missing
```

`able` says whether the spell is ready. `missing` says whether the target has no wound from the same spell yet.

## Pays

```rust
gain > delay
```

`delay` is how many seconds the dot costs after the fight. The hero drinks to get back the mana, and in the example this extra drinking takes 1 second of the [rest](/game/rest). The sign `>` means “more than”. The gain is 2 seconds, so the dot pays.

## Late

After a late cast, the stay is 3 seconds. That makes 0.75 ticks, a burn of 6 points and a gain of 0.8 seconds. This is less than the delay of 1 second, so the dot does not pay. A direct blow is better then, because its damage comes at once.

## Weak opponent

A weak opponent is defeated before the dot can do much damage. So the hero skips the dot.
