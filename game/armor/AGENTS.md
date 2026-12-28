Armor is the covering of a character in a [game](/game) that takes away a share of the damage from every physical blow that hits.

# Dictionary

In the dictionary, armor is first of all a [protective covering](https://en.wiktionary.org/wiki/armor). It can also mean [military vehicles](https://dictionary.cambridge.org/dictionary/english/armor). Here it is the protective covering, and the one who has it is a character in a game. The vehicles are not meant.

# Etymology

*Armor* came into English from French. It goes back to a [Latin word](https://en.wiktionary.org/wiki/armor) that meant *equipment*.

# Usage

Other people use the word as well, and most of them do not mean a character in a game.

## Clothing

[Body armor](https://en.wikipedia.org/wiki/Body_armor) is clothing that protects the body. This comes closest to the meaning here, but the person who wears it is a real one.

## Animals

Some animals have [armor](https://en.wikipedia.org/wiki/Armour_(anatomy)) that is part of their body, such as a shell. This is another meaning, because the animal is not a character in a game.

## Vehicles

A tank has [armor](https://en.wikipedia.org/wiki/Vehicle_armour), too. This is another meaning, because it protects a vehicle and not a character.

# Blow

The [hero](/game/hero) in the example is a mage, who casts spells, and the [enemy](/game/enemy) is a wolf. The mage's armor is a robe, and the wolf's is its hide. The mage strikes the wolf. A blow is physical, so the hide takes away a share of its damage.

## Same sheet

A character sheet lists what a character can do. The hero and the enemy have the same kind of sheet, so armor works in the same way for both.

## Frost spell

A frost spell is not a blow. It bypasses the armor, so the hide takes nothing away from its damage.

## Dodge

A dodge is something else than armor. Whoever dodges a blow avoids the whole hit, and armor takes away only a share of it.

# Share

```rust
min(0.75, armor / (armor + half))
```

The share says what part of a blow the armor takes away. `armor` is the number for the defender's armor, here 1250 for the wolf. `half` has its own heading below, and here it is 1250, too. So the share is 0.5.

## Cap

`min` takes the smaller of two numbers, so the share never rises above 0.75. This is the cap for physical damage. However much armor the defender has, at least a quarter of each blow that hits gets through.

# Half

```rust
400.0 + 85.0 * level
```

`half` is the amount of armor that takes away half of a blow. `level` is the level of the attacker, here 10 for the mage, so the result is 1250. The wolf has exactly this much armor.

## Level scale

The line is an example of a scale that rises with the level. The higher the attacker's level, the more armor the defender needs for the same share.

# Hit

```rust
raw * (1.0 - share)
```

The hit is the damage that is left after the armor. `raw` is the damage before it, here 10 for the mage's blow. With a share of 0.5, the hit does 5 damage to the wolf's [health](/game/health).

## Magic

The alternative to the blow is magic. Because it bypasses the armor, this line does not count for it. A spell with 10 damage would do all 10.

# Crack

```rust
max(armor - soften, 0.0)
```

The crack is the armor that remains after an armor loss. `soften` is how much armor the wolf loses, here 1250. That is all it has, so the crack is 0. `max` takes the larger of two numbers, so the result is never below zero.

# Gain

```rust
(bare - through) * force * stay
```

The gain is the additional damage that gets through because of the armor loss. `force` is the physical damage per second before the armor, here 10. `stay` is how many seconds the armor loss lasts, here 1. The other two words have their own headings below. The result is 5 additional damage.

## Through

```rust
1.0 - share
```

`through` is the part of a blow that gets through before the armor loss. With a share of 0.5, it is 0.5.

## Bare

```rust
1.0 - min(0.75, crack / (crack + half))
```

`bare` is the part of a blow that gets through after the armor loss. The line calculates the share again, with the crack in place of the armor. Here the crack is 0, so `bare` is 1.0, and the whole blow gets through.

## Magic

For magic, the gain is zero. It bypasses the armor anyway, so an armor loss changes nothing for it.
