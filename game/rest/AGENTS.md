A rest is a pause between two [fights](/game/fight) in a [game](/game) in which a [hero](/game/hero) or an [enemy](/game/enemy) gets back [health](/game/health) or mana, the power that [spells](/game/spell) use up.

# Etymology

*Rest* goes back to the Old English [*ræst*](https://en.wiktionary.org/wiki/ræst), which could mean a *resting place*. Here, however, a rest is not a place but a time.

# Dictionary

In the dictionary, a rest can be a [pause in which somebody recovers](https://dictionary.cambridge.org/dictionary/english/rest). This is the sense meant here. The word can also stand for [what remains of something](https://en.wiktionary.org/wiki/rest), and this sense is not meant.

A full recovery comes close to a rest, but it is not the same. A rest can also end while some health or mana is still missing.

# Usage

Other people use the word as well, and not all of them think of recovery.

## Physics

In physics, the [rest mass](https://en.wikipedia.org/wiki/Rest_mass) is the mass of a body that does not move. This is another meaning, because it is about a mass and not about a time.

## Music

In music, a rest is a [silence](https://en.wikipedia.org/wiki/Rest_(music)) of a certain length. This is a time, but still another meaning, because the silence belongs to the music and nobody has to recover in it.

## Training

In [interval training](https://en.wikipedia.org/wiki/Interval_training), a rest is the interval between two efforts. This comes close to the meaning here, because the body recovers before it has to work again. In a game, the next effort is the next fight.

# Next fight

The example is a mage, a hero who casts spells. The mage has fought a wolf and now has less health and less mana than before. The next fight will require some of both.

```rust
health >= need && mana >= target
```

The mage can return to fighting if this line is true. `health` and `mana` are what the mage has at the moment. `need` is the health that the next fight requires, and `target` is the mana. The sign `>=` means “at least”, and `&&` means “and”.

## Enemy

An enemy can rest, too. The character sheet, which lists what a character can do, is of the same kind for both sides. So the same line applies to the hero and the enemy, and only the numbers depend on the opponent.

## Weak opponent

Against a weak opponent, a part of the strength is sufficient. If `need` is 10 points of health, the 12 that the wolf's bite has left are already enough. As soon as the mana is enough as well, the mage can depart early, without a full recovery.

## Strong opponent

Against a strong opponent, the mage needs a full recovery. Then `need` is the full health of 20 points, and `target` is the full 40 mana. Now 12 points are not enough, and the mage has to wait.

# Health time

```rust
max(0.0, need - have) / rate
```

The health time is how many seconds it takes until the mage has enough health. `have` is the health at the start of the rest, here 12 points. `rate` is the health that food gives back per second, here 1.6. For the full 20 points, 8 are missing, so the health time is 5 seconds.

## Enough health

`max` takes the larger of two numbers, so the result is never below zero. Against the weak opponent, the mage has more health than necessary, and the health time is 0. But the mana has a time of its own.

# Mana time

```rust
max(0.0, target - reserve) / water
```

The mana time is how many seconds it takes until the mage has enough mana. `reserve` is the mana at the start of the rest, here 30. `water` is the mana that water gives back per second, here 4. For the full 40, 10 are missing, so the mana time is 2.5 seconds.

This part of the rest is called a [drink](/game/rest/drink) and has a text of its own. So a single rest has two times, one for the health and one for the mana.

# Duration

```rust
max(health_time, mana_time)
```

The duration is how many seconds the whole rest takes. The mage sits down for the meal and the water together, so the two times overlap and are not added. Only the longer one counts. With 5 seconds for the health and 2.5 for the mana, the rest takes 5 seconds.

## Interruption

The mage has to stay seated, because a movement interrupts the rest. A hit interrupts it, too.

## Known opponent

The duration can be calculated in advance only if `need` and `target` are known. For this, the mage has to know the next opponent.

# Unknown opponent

If the next opponent is unknown, nobody can say how much health and mana the fight will require. Then the mage compares the health and the mana with a share of their full values. One line decides about the meal and another about the drink.

## Meal

```rust
upkeep && hungry
```

The mage starts to eat if this line is true. Its answer is called `eating`. It consists of two questions: whether a meal can begin now, and whether the mage needs one.

## Upkeep

```rust
able && missing
```

`upkeep` says whether a meal can begin now. `able` says whether the mage has food, and `missing` says that no meal is under way yet. The same line decides about the [upkeep](/game/upkeep) of a spell.

## Hungry

```rust
health < 0.8 * full
```

`hungry` says whether the mage needs a meal. `full` is the full health of 20 points, so the limit is 16. The sign `<` means “less than”. With 12 points, the mage is hungry and eats, provided that there is food.

## Risk

The share is fixed, so it is the same for every opponent. A mage with 16 points is not hungry and does not start a meal, but a strong opponent may require more. So there is a risk of defeat.

## Thirst

```rust
mana < 0.4 * capacity
```

For the drink, the mana is compared in the same way. `capacity` is the maximum of 40 mana, so the limit is 16 here, too. With 30 mana, the mage is not thirsty and does not start to drink. Both lines are meant for a mage who still expects an opponent.

# Walk

If there is no opponent ahead, the mage departs immediately. On the walk, there is a natural recovery, which needs neither a meal nor water. It is not a rest, because the mage does not pause for it.
