Evasion is a [spell](/game/spell) in a [game](/game) with which a rogue has a higher chance to dodge blows for a limited time.

# Dictionary

In the dictionary, evasion is the [avoidance of something or somebody](https://dictionary.cambridge.org/dictionary/english/evasion). This is the sense here, and what the rogue avoids is a blow. The word can also stand for avoiding [an argument](https://en.wiktionary.org/wiki/evasion), for example with an excuse, or for avoiding [a duty](https://dictionary.cambridge.org/dictionary/english/evasion). These two senses are not meant.

# Etymology

*Evasion* came into English from French. It goes back to a [Latin word](https://en.wiktionary.org/wiki/evasion) that meant *escape*.

# Usage

Other people use the word as well, and none of the three examples is about a blow.

## Transport

In public transport, [fare evasion](https://en.wikipedia.org/wiki/Fare_evasion) means that somebody travels without paying the fare. This is another meaning, because the passenger avoids a payment.

## Tax

In [tax evasion](https://en.wikipedia.org/wiki/Tax_evasion), somebody conceals something from the tax office in order to pay less. This is another meaning, too, because it is about a duty.

## Debate

In a debate, a speaker can [dodge a question](https://en.wikipedia.org/wiki/Question_dodging) by not answering it. This is another meaning, although the verb is the same as for a blow.

# Rogue

The [hero](/game/hero) in the example is a rogue in a [fight](/game/fight) against two wolves. Evasion gives the rogue a higher chance to dodge. Whoever dodges a blow takes no [damage](/game/damage) from it. A chance is not a certainty, so some blows can still hit.

## Shield

A shield is different, because it catches a fixed amount of damage. How much Evasion prevents depends on how many blows come and how strong they are.

## Same sheet

A character sheet lists what a character can do. The hero and the [enemy](/game/enemy) have the same kind of sheet. So Evasion works in the same way if the rogue is the enemy.

# Swings

A swing here is one blow of an attacker, such as the bite of a wolf. Evasion works only against physical blows. The only swings that count are those of attackers whose target is the rogue.

## Frost spell

A frost spell is not a physical blow. The rogue cannot dodge it with Evasion, so it is not counted.

## Casting

Whoever is casting a spell cannot dodge. A rogue who does this during Evasion loses the dodge for that time.

# Window

```rust
attackers * swings * blow * extra
```

The window is the time in which Evasion works. The line says how much damage the rogue avoids in it on average. All numbers here are invented. With the values below, the result is 8 points of [health](/game/health).

## Attackers

`attackers` is how many enemies strike at the rogue, here 2 wolves.

## Swings per wolf

`swings` is how many times each wolf bites during the window, here 1.

## Blow

`blow` is the damage of one bite that hits, here 8 points.

## Extra

`extra` is the share of the blows that the rogue dodges only because of Evasion, here 0.5.

## Alternative

The alternative is the same rogue without Evasion. A blow that this rogue would dodge anyway is not a gain, so `extra` leaves it out.

## Average

The result is an average and does not say what happens in a single fight. In the example there are two bites. The rogue may avoid both, one or none of them because of Evasion.

# Button

```rust
ready && attackers > 1.0
```

The rogue presses the button for Evasion if this line is true. The sign `&&` means “and”, so both parts have to be true. The sign `>` means “more than”, so there have to be at least two attackers.

## Ready

`ready` means that the cooldown is over. The cooldown is the wait until the same spell is possible again.

## Opening

The opening is the beginning of the fight. If a pair of wolves attacks there, the line is true at once, as long as Evasion is ready.

## Add

An add is an enemy that joins a fight later. If the rogue presses the button before its arrival, the press is too early. A part of the window then passes while only one enemy strikes.

## Spellcaster

A spellcaster attacks with spells, and Evasion does not help against them. So it is not counted in `attackers`. One wolf and one spellcaster make only one attacker, and the line is false.

## Log

The log is the record of the fight. It can contain an attack of an unknown kind. Whoever counts it as a blow may count too many attackers, because it could also have been a spell.

# Emergency

An emergency is the exception to the line of the button. A lone attacker is not enough for that line, but its next blow can be lethal. Then Evasion can save the rogue.

## Separate rule

The emergency has a rule of its own. This rule looks at the rogue's health and not at the number of attackers.

## Routine fight

In a routine fight, a single enemy is no danger to the rogue. Evasion would then be a waste of the cooldown, because it might be missing in the next emergency.
