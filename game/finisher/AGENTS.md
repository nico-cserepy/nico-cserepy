A finisher is an action in a [fight](/game/fight) that uses up all the points a character has collected with earlier blows, and its effect grows with their number.

# Dictionary

In the dictionary, a finisher can be a [finishing move](https://en.wiktionary.org/wiki/finisher), and this is the sense meant here. The word can also mean a [worker who finishes furniture](https://en.wiktionary.org/wiki/finisher), a [machine that finishes something](https://dictionary.cambridge.org/dictionary/english/finisher) or an [athlete who completes a race](https://dictionary.cambridge.org/dictionary/english/finisher). These other senses are not meant.

# Etymology

*Finisher* is made up of [*finish* and the suffix *-er*](https://en.wiktionary.org/wiki/finisher). So it is somebody or something that finishes.

# Usage

Other people use the word as well, and they do not mean an action that uses up points.

## Wrestling

In professional wrestling, a finisher is a wrestler's [signature move](https://en.wikipedia.org/wiki/Finisher_(professional_wrestling)) that is meant to end the match. This comes closest to the meaning here, but the wrestler does not collect points for it.

## Road

In road building, a finisher is a [machine that lays asphalt](https://en.wikipedia.org/wiki/Paver_(vehicle)). This is another meaning, because the machine is not an action.

## Race

In a race such as a [marathon](https://en.wikipedia.org/wiki/Marathon), a finisher is a runner who reaches the end. This is another meaning, too, because the finisher is a person.

# Combo

In the example, the [hero](/game/hero) is a rogue, who fights the [enemy](/game/enemy) at close range. The rogue's blows against the enemy bring points, which are called combo points. The rogue can have at most 5 of them.

## Hit

If the finisher hits, it spends all the points at once, whether there are two or five. The rogue then has to begin again at zero.

## Miss

If the finisher misses, the rogue keeps the points and can use them for another attempt.

## Bleed

A finisher can do its [damage](/game/damage) in one hit. The alternative is a bleed, which does the damage in small portions one after another.

## Killing blow

A killing blow is something different. It is the blow that takes the enemy's last [health](/game/health), and any blow can do that. A finisher is still a finisher if the enemy survives it.

## Both sides

The enemy can be a rogue, too. Both sides have the same kind of character sheet, the list of what a character can do. So a finisher follows the same rules for both.

# Bonus

```rust
combo * (step + attack * 0.0444)
```

The bonus is the damage that the points add to a finisher. `combo` is the number of points, here 2. `step` is a fixed amount for each point, here 3. `attack` is the rogue's attack power, a number for the strength of the attacks, here 50. So the bonus is 10.44.

## Coefficient

The number 0.0444 is a coefficient. It says what share of the attack power is added for each point, here 2.22. The number is only an example.

## Total

The bonus is not the total damage. The finisher also has a base damage, to which the bonus is added. The enemy's [armor](/game/armor) then takes away a share of the sum.

# Button

```rust
able && twice
```

This line says whether the rogue presses the button for the finisher now. `able` is yes if the finisher is ready. `twice` is yes if there are enough points. The sign `&&` means “and”, so both have to be yes.

## Twice

```rust
combo >= 2.0
```

The sign `>=` means “at least”. So two points are enough, and with one point the rogue waits.

## Early spending

Two points are fewer than the limit, so the rogue spends them early. This suits a weak enemy, who may be defeated before the rogue has collected five.

# Target

The target is the enemy against whom the rogue has collected the points. They count only against this enemy.

## Switch

If the rogue switches to another target, the points are lost.

## Death

If the target dies before the finisher, the points are lost as well.

## Strong opponent

A strong enemy lasts longer. Against such an enemy, the rogue collects the full count of five points before the finisher.

## Last chance

A forecast is a [prediction](/agents/prediction), here of how long the target will still last. It shows the last chance for the finisher. After that, the target is dead and the points are lost.

# Haste

Haste is an alternative way to spend the points. This finisher raises the rogue's attack speed for a while, so the blows follow each other faster. The number of points decides how long the haste lasts.
