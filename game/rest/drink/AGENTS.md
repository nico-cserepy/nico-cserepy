A drink is the part of a [rest](/game/rest) in which a [hero](/game/hero) or an [enemy](/game/enemy) in a [game](/game) sits and uses water to get back mana, the power that [spells](/game/spell) use up.

# Dictionary

In the dictionary, to drink is to [swallow a liquid](https://en.wiktionary.org/wiki/drink), and this is the nearest sense. A drink can also be a [serving](https://dictionary.cambridge.org/dictionary/english/drink), such as a glass of water. Neither is meant. Here a drink is the time that the drinking takes, and it is counted in seconds.

# Etymology

*Drink* goes back to an [Old English word](https://en.wiktionary.org/wiki/drink) that meant *to swallow*.

# Usage

Other people use the word as well, and most of them do not think of a time.

## Physiology

In physiology, [drinking](https://en.wikipedia.org/wiki/Drinking) is the swallowing of a liquid. This is another meaning, because it is about what the body does and not about how long it takes.

## Sport

A [sports drink](https://en.wikipedia.org/wiki/Sports_drink) is water with salts in it. This is another meaning, too, because the word stands for the liquid itself.

## Football

At the [2014 World Cup](https://en.wikipedia.org/wiki/2014_FIFA_World_Cup), there were breaks for drinking because of the heat. This comes close to the meaning here, because such a break is a time in which people recover.

# Seat

The example is a hero who casts spells, called a mage. The mage has 40 mana when it is full. A frost spell has cost 10, so 30 are left. After the [fight](/game/fight), the mage sits down and drinks, and mana comes back with every second. This needs a supply of water.

## Stop

```rust
mana >= target
```

The mage can stop drinking if this line is true. `mana` is what the mage has at the moment, and `target` is what the next opponent requires, here the full 40. The sign `>=` means “at least”. With 30 mana, the answer is no, so the mage goes on drinking.

## Interruption

A movement breaks off the drink, so the mage has to stay seated. During a fight, drinking is not allowed at all.

## Potion

A potion is not a drink in this sense, although it is swallowed. It works in a fight and at once, so there is no time to count. But it has its price.

## Enemy

An enemy can drink, too. The character sheet, which lists what a character can do, is of the same kind for both sides. So the same lines apply to the hero and the enemy.

# Refill

```rust
select(0.0, cost / rate, restores)
```

The refill is how many seconds of drinking one spell causes. `cost` is the mana that the spell uses up, here 10 for the frost spell. `rate` is the mana that water gives back per second, here 4. So the refill is 2.5 seconds.

## Restores

```rust
rate > 0.0
```

`restores` says whether drinking gives back any mana. The sign `>` means “more than”. `select` takes the second value if the answer is yes, and otherwise the first. So the refill is 0 if the water gives nothing back.

## Known opponent

The refill is meant for a mage who knows the next opponent and recovers fully before the fight. Then all the mana that a spell uses up has to come back.

# Overtime

```rust
max(0.0, drinking - eating)
```

The overtime is how many seconds the mage still drinks when the meal is over. `eating` is how long the meal takes, which gives back [health](/game/health). After the bite of a wolf, that is 5 seconds. `max` takes the larger of two numbers, so the overtime is never below zero.

## Drinking

```rust
deficit + refill
```

`drinking` is how many seconds the mage has to drink in all. `deficit` is the drinking time that was already due before the spell, here 0. With the refill of 2.5 seconds, the drinking takes 2.5 seconds. The meal takes longer, so the overtime is 0.

# Delay

```rust
min(refill, overtime)
```

The delay is how many seconds longer the rest takes because of the spell. `min` takes the smaller of two numbers. The refill is 2.5 seconds and the overtime is 0, so the delay is 0. The mage eats and drinks at the same time, and the whole refill fits into the meal.

## Larger deficit

Suppose that the deficit is 4 seconds. Then the drinking takes 6.5 seconds, and the overtime is 1.5. The delay is 1.5 seconds, too, because the rest of the refill still overlaps with the meal.

# Button

```rust
gain > delay
```

This line says whether the mage should press the button for the spell. `gain` is how many seconds the spell saves in the fight and at the meal, here 2. The delay is 0, so the answer is yes. With the larger deficit, the delay is 1.5, and the answer is still yes.

## Damage

A wand is a stick that shoots magic. While the mage casts the spell, the wand does not shoot. So the [damage](/game/damage) of these forgone shots has to be subtracted from the damage of the spell. Only what remains counts towards the gain.

## Slow

Some spells slow the enemy down. This line does not judge that effect, because there is a separate rule for it.

# Thirst

```rust
upkeep && thirsty
```

Sometimes the mage does not know the next opponent, so nobody can say how much mana the fight will require. Then this line decides whether the mage starts to drink, much as another one decides about the start of a meal. The sign `&&` means “and”, so both answers have to be yes.

## Upkeep

```rust
able && missing
```

`upkeep` says whether a drink can begin now. `able` says whether the mage has water and can use the button for it.

## Missing

```rust
active == false
```

`missing` says that no drink is under way yet. `active` says whether the mage is drinking at the moment, and the sign `==` asks whether two values are equal. So a mage who is already drinking does not start again.

## Thirsty

```rust
mana < 0.4 * capacity
```

The mage is thirsty if this line is true. `capacity` is the maximum of 40 mana, so the limit is 16. The sign `<` means “less than”. With 30 mana, the mage is not thirsty and does not start to drink.
