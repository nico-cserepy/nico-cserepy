A heal is a [spell](/game/spell) that gives lost [health](/game/health) back to a character in a [game](/game).

# Dictionary

In the dictionary, to heal is [to get well again](https://dictionary.cambridge.org/dictionary/english/heal), as a wound does. A heal can also be [a spell that gives back health](https://en.wiktionary.org/wiki/heal) in a game. Only this second sense is meant here.

# Etymology

*Heal* goes back to an [Old English word](https://en.wiktionary.org/wiki/heal) that is related to *whole*.

# Usage

Other people use the word as well, and not all of them mean a spell.

## Medicine

In medicine, a wound heals when the body [replaces the damaged tissue](https://en.wikipedia.org/wiki/Wound_healing). This is another meaning, because the body does it by itself and nobody casts a spell.

## Materials

A [self-healing material](https://en.wikipedia.org/wiki/Self-healing_material) can close a crack in itself. This is another meaning, too, because a material has no health in points.

## Games

In many games, a [healer](https://en.wikipedia.org/wiki/Healer_(video_games)) is a character whose task is to give health back to allies. This is the meaning here.

# Health

A heal adds points of health. The caster can give them to itself or to a companion, who is on the same side.

## Hero and enemy

The [hero](/game/hero) and the [enemy](/game/enemy) have the same kind of character sheet, the list of what a character can do. So an enemy can heal as well, and the same rules hold for it.

## Shield

A shield is not a heal. It takes [damage](/game/damage) in place of the character and so prevents a loss. Health that is already lost does not come back through it.

## Food

Food gives health back, too, but only after the [fight](/game/fight), during a [rest](/game/rest). It is a meal and not a spell, so it is not a heal.

# Restored

```rust
min(amount, full - health)
```

The line says how many points a heal really gives back. The example is a hero whom an enemy has struck, and its numbers are invented. `amount` is what the spell can give, here 10 points. `full` is the hero's maximum of 20, and `health` is the 12 points left after the blow.

So 8 points are missing. `min` takes the smaller of two numbers, and the heal restores 8.

## Excess

Health never rises above the maximum, so the excess points are lost. The [cast](/game/cast), which is the single use of the spell, has still used up mana for them. Mana is the power that spells cost.

# Overheal

```rust
amount - restored
```

The overheal is the part of a heal that has no effect. The spell could give 10 points and `restored` is 8, so the overheal is 2.

## Waste

Overheal is waste, because the hero pays the full cost of the spell in any case. A heal that restores 8 points costs as much as one that restores all 10.

# Danger

```rust
health <= incoming
```

A character is in danger if this line is true. `incoming` is the damage that the remaining blows are expected to do. It is a forecast, so it can be wrong. The sign `<=` means “at most”. Equal numbers count as danger, too, because a character with no health left is defeated.

Suppose that the enemy's next blows will do 16 damage together. The hero has 12 health, so the line is true, and the hero needs a heal.

## Target

The target is the character who receives the heal. To choose it, the hero asks whom the next blow will hit. Whoever would not survive without a heal has priority.

## Safe companion

A companion can have less health than the others and still be safe, because no blow is coming. Then the companion can wait. The lowest health alone does not decide who is healed first.

# Deadline

```rust
cast + delay < lethal
```

A heal comes in time if this line is true. All three values are in seconds. `cast` is the time from the start of the spell to its effect, here 2.0. `delay` is what pushback adds, here 0.5. Pushback means that a hit moves the end of a cast to a later time.

`lethal` is the time from the start of the cast to the blow that would defeat the target. Suppose that it is 2.4 seconds. Without pushback, the heal would come in time. With it, the heal takes 2.5 seconds and comes too late.

## Before the blow

The sign `<` means “less than”, so the heal has to take effect before the blow and not at the same moment. A tie counts as too late. This is a safety margin, because nobody should rely on the heal coming first.

## Interrupt

An enemy's heal has a deadline of another kind. An [interrupt](/game/interrupt), which stops a cast, has to land before the heal takes effect. Then the enemy gets no health back.

# Ticks

A gradual heal does not give all its points at once. It gives them in ticks, small portions one after another. So it has to start early, before the danger is great.

## Survival

The sum of all the ticks does not show whether the target survives. The target has to survive each single blow with the health that it has at that moment. Ticks that come after a lethal blow no longer help.

# Button

```rust
able && hurt
```

A press of the button casts the heal if this line is true. `able` says whether the spell is ready for use, and `hurt` says whether the target has lost enough health. The sign `&&` means “and”, so both have to be true.

## Hurt

```rust
health < 0.5 * full
```

The target counts as hurt if it has less than half of its full health. With a maximum of 20, the limit is 10. The hero in the example has 12, so the button does not cast the heal.

## Shortcut

The fixed limit is a shortcut for a moment when there is no forecast of the incoming damage. It can be wrong. In the example, the hero is not hurt by this rule, but 16 incoming damage would still be a danger. If there is a forecast, the line for the danger is the better guide.
