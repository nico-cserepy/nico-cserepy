Armor is a covering, such as a robe or a hide, that takes away a share of the damage when a character in a [game](/game) is hit by a physical blow.

# Etymology

*Armor* came into English [through French](https://en.wiktionary.org/wiki/armor). It goes back to the Latin [*armatura*](https://en.wiktionary.org/wiki/armatura#Latin), which meant *equipment*. So the origin alone does not say that armor protects.

# Dictionary

In the dictionary, armor is a [protective covering](https://en.wiktionary.org/wiki/armor), and this is the sense meant here. In a game, the protection is also a number. The word can stand for [military vehicles](https://dictionary.cambridge.org/dictionary/english/armor) as well, and this other sense is not meant.

# Usage

Other people use the word for coverings of very different kinds.

## Vehicles

A tank has [vehicle armor](https://en.wikipedia.org/wiki/Vehicle_armour). Here the word means the covering of the vehicle and not the vehicle itself. This is close to the meaning in this text, but a tank is not a character in a game.

## Clothing

[Body armor](https://en.wikipedia.org/wiki/Body_armor) is clothing that protects the body. This is close to the meaning here, too, but it protects a real person.

## Animals

The shell of an animal is also called [armor](https://en.wikipedia.org/wiki/Armour_(anatomy)). It is a covering, but not a piece of clothing. In a game, too, armor need not be clothing.

# Blow

The example is a [fight](/game/fight). The [hero](/game/hero) is a mage, who casts spells, and the [enemy](/game/enemy) is a wolf. The mage's armor is a robe, and the wolf's armor is its hide. Both work against physical blows.

## Same sheet

The hero and the enemy have the same kind of character sheet, the list of what a character can do. So the same lines apply whether the mage strikes the wolf or the wolf bites the mage.

## Frost spell

A frost [spell](/game/spell) is not a physical blow. It bypasses the armor, so the hide does not help the wolf against it.

## Dodge

Whoever dodges a blow avoids the whole hit. Armor is different, because it takes away only a part.

# Share

```rust
min(0.75, armor / (armor + half))
```

The share says how large this part is. `armor` is the armor of the defender, the one who is hit. Here this is the wolf, with 1250.

## Cap

`min` takes the smaller of two numbers, so the share is never greater than 0.75. This limit is called the cap. However much armor the defender has, at least a quarter of a physical blow gets through.

## Result

In the example, `half` is 1250, too. Then 1250 is divided by 2500, and the share is 0.5. This is below the cap. The armor belongs to the defender, but `half` depends on the attacker.

# Half

```rust
400.0 + 85.0 * level
```

`half` is the amount of armor that takes away half of a blow. `level` is the level of the attacker, the step that a character reaches by [leveling](/game/leveling). The mage is on level 10, so the result is 1250. The wolf has exactly this much armor.

## Level scale

The line is an example of a level scale, in which a number grows with the level. The higher the attacker's level, the more armor is needed to take away half of the blow.

# Hit

```rust
raw * (1.0 - share)
```

The hit is what is left of the blow after the armor. `raw` is the strength of the blow before it, here 10 points for a blow of the mage. With a share of 0.5, the wolf takes 5 points of [damage](/game/damage).

## Magic

The alternative to the blow is magic, such as the frost spell. The armor takes nothing away from it. If the mage stays with physical blows, more damage gets through only when the wolf has less armor.

# Crack

```rust
max(armor - soften, 0.0)
```

The crack is the armor that remains after a loss. `soften` is the size of the loss, here 1250. The wolf had 1250, so nothing remains.

## Zero

`max` takes the larger of two numbers. So the remaining armor is never below zero, even if the loss is greater than the armor.

# Gain

```rust
(bare - through) * force * stay
```

The gain is the additional damage that the armor loss brings. `bare` and `through` are the parts of a blow that get past the armor, after the loss and before it. Here they are 1 and 0.5.

## Through

```rust
1.0 - share
```

This is the passage before the loss. The share is 0.5, so the other half of the blow gets through.

## Bare

```rust
1.0 - min(0.75, crack / (crack + half))
```

This is the passage after the loss. The line calculates the share again, but with the remaining armor. `crack` is 0, so the new share is 0, and the whole blow gets through.

## Force

`force` is the physical damage per second before the armor takes its share, here 10 points.

## Stay

`stay` is how many seconds the armor loss works, here 1. So the gain is 0.5 times 10 times 1, which is 5 points of damage.

## Magic damage

For magic, the gain is zero. It bypasses the armor anyway, so it does not matter how much of the armor is left.
