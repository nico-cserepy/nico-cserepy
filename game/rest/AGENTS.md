A rest in a [game](/game) is a pause before the next [fight](/game/fight) in which a character sits and eats or drinks to get back [health](/game/health) or mana, the power that spells use up.

# Dictionary

In the dictionary, a rest can be a [pause for recovery](https://dictionary.cambridge.org/dictionary/english/rest), and this is the sense meant here. It can also be [the remainder](https://en.wiktionary.org/wiki/rest), which is what is left over. The remainder is not meant.

## Nearest sense

It is easy to think of a rest as a full recovery. Here a rest can also end earlier, as soon as the character is strong enough for the next fight.

# Etymology

*Rest* goes back to an [Old English word](https://en.wiktionary.org/wiki/rest) that meant a *pause*.

# Usage

Other people use the word as well, and not all of them think of recovery.

## Music

In music, a rest is a [silence](https://en.wikipedia.org/wiki/Rest_(music)). This is another meaning, because the silence is part of the piece and nobody has to recover in it.

## Training

In [interval training](https://en.wikipedia.org/wiki/Interval_training), a rest is the interval between two efforts. This comes close to the meaning here, because another effort follows the pause.

## Physics

In physics, the [rest mass](https://en.wikipedia.org/wiki/Rest_mass) is the mass of a body that is not moving. This is another meaning, because the body does not recover from anything.

# Next fight

How long a rest has to be depends on the next fight. The [hero](/game/hero) in the example is a mage, who casts spells and has 20 health and 40 mana when both are full. After a wolf's bite, the mage has 12 health left, as in the text on [leveling](/game/leveling), and 30 mana.

## Return

```rust
health >= need && mana >= target
```

The mage can return to fighting if this line is true. `health` and `mana` are what the mage has at the moment. `need` is the health that the next fight requires, and `target` is the mana for it. The sign `>=` means “at least”, and `&&` means “and”, so both parts have to be true.

## Strong opponent

Before a strong opponent, the mage recovers fully. Then `need` is 20 health and `target` is 40 mana.

## Weak opponent

Against a weak opponent, 10 health is enough. The mage already has 12, so there is no need to eat. As soon as the mana is sufficient, too, the mage can leave early, without full health.

## Enemy

An [enemy](/game/enemy) can rest, too. The character sheet, which lists what a character can do, is of the same kind for the hero and the enemy. So the same lines apply to both.

# Health time

```rust
max(0.0, need - have) / rate
```

The health time is how many seconds the mage has to eat. `need` is the full 20 health, `have` is the 12 left after the bite, and `rate` is the health that food gives back per second, here 1.6. That makes 5 seconds.

`max` takes the larger of two numbers. So the time is 0 if the mage already has more health than necessary, as before the weak opponent.

# Mana time

```rust
max(0.0, target - reserve) / water
```

The mana time is how many seconds the mage has to drink. `target` is the full 40 mana, `reserve` is the 30 that the mage still has, and `water` is the mana that drinking gives back per second, here 4. That makes 2.5 seconds.

# Duration

```rust
max(health_time, mana_time)
```

The duration is how many seconds the whole rest takes. The mage sits and has the meal and the water together, so the two times are not added, and the longer one counts. With 5 seconds for the health and 2.5 for the mana, the rest takes 5 seconds.

## Interruption

A hit breaks off the rest, and so does a movement. The mage has to stay seated until the rest is over.

# Unknown opponent

Sometimes the mage does not know who the next opponent will be. Then nobody can say how much health the fight will require. Instead, the mage starts to eat or drink when health or mana falls below a fixed share of the maximum.

## Meal start

Three lines decide whether the mage starts a meal.

### Upkeep

```rust
able && missing
```

`upkeep` says whether a meal can begin now. `able` says whether the mage has food, and `missing` says whether there is no meal under way yet.

### Hungry

```rust
health < 0.8 * full
```

The mage is hungry if this line is true. `full` is the maximum of 20 health, so the limit is 16. The sign `<` means “less than”. With 12 health, the mage is hungry.

### Eating

```rust
upkeep && hungry
```

The mage starts to eat if both words get a yes. With food at hand and no meal under way, that is the case after the bite.

### Risk

The fixed share brings a risk of defeat. A mage with 16 health does not start a meal, although a strong opponent may require all 20.

## Drink start

The mage starts to drink when thirsty.

### Thirst

```rust
mana < 0.4 * capacity
```

The mage is thirsty if this line is true. `capacity` is the maximum of 40 mana, so the limit is 16. With 30 mana, the mage is not thirsty and does not drink.

# Walk

If there is no opponent, the mage does not sit down but departs immediately. On the walk, the mage recovers naturally, with no food or water.
