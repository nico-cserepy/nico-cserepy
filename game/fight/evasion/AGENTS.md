Evasion is a [spell](/game/spell) in a [fight](/game/fight) in a [game](/game) that gives a rogue, for a limited time, a better chance to dodge blows.

# Etymology

*Evasion* came into English from [French](https://en.wiktionary.org/wiki/evasion). It goes back to the Latin [*evasio*](https://en.wiktionary.org/wiki/evasio#Latin), which meant *escape*. The origin leaves open what somebody escapes from.

# Dictionary

In the dictionary, evasion is the [avoidance of something](https://dictionary.cambridge.org/dictionary/english/evasion). This is the sense here, and what is avoided is a blow. The word can also mean that somebody avoids [an argument](https://en.wiktionary.org/wiki/evasion) or [a duty](https://dictionary.cambridge.org/dictionary/english/evasion). These two senses are not meant, but other people use the word for them.

# Usage

In all three examples, somebody avoids something, but it is never a blow.

## Transport

In transport, [fare evasion](https://en.wikipedia.org/wiki/Fare_evasion) means that somebody travels without paying the fare. This is another meaning, because a duty is avoided.

## Tax

[Tax evasion](https://en.wikipedia.org/wiki/Tax_evasion) means that somebody conceals something in order to pay less tax. This is another meaning as well, and again it is about a duty.

## Debate

In a debate, somebody can avoid a question instead of answering it. This is called [question dodging](https://en.wikipedia.org/wiki/Question_dodging). It is another meaning, too, although the word *dodge* is the same as in a fight.

# Rogue

In the example, the [hero](/game/hero) is a rogue, who fights at close range, and the [enemies](/game/enemy) are two wolves. To dodge a blow is to avoid it completely. Evasion is the spell with which the rogue raises the chance of this.

## Same sheet

A character sheet lists what a character can do. The hero and the enemy have the same kind of sheet. So an enemy can be a rogue with Evasion, too, and then it is the hero's blows that may be dodged.

## Shield

A shield also protects a character, but in a different way. It takes a fixed amount of [damage](/game/damage) in place of the character. With Evasion, no amount is fixed, because chance decides whether a blow is dodged.

# Swings

A swing is an attack with a physical blow, and the bite of a wolf is one, too. Evasion works only against swings.

## Frost spell

A frost spell is not a physical blow, so it is excluded. Evasion does not help the rogue against it.

## Target

A swing counts only if the rogue is the attacker's target. If a wolf bites somebody else, there is nothing for the rogue to dodge.

## Casting

Whoever is [casting](/game/cast) a spell loses the dodge during this time. So a swing that comes during a cast does not count either.

# Window

```rust
attackers * swings * blow * extra
```

A [window](/computer/window) is a limited time, and here it is the time in which Evasion works. The line says how much damage the rogue avoids in one window because of the spell.

`attackers` is how many enemies are attacking the rogue, here the 2 wolves. `swings` is how often each wolf bites during the window, here once. `blow` is the damage of one bite, here 8.

## Extra

`extra` is the additional share of the swings that the rogue dodges, here 0.5. The comparison is with the same rogue without Evasion. The two bites would do 16 damage together, and half of this is 8. So the window is worth 8 damage.

## Average

This result is an average. In a single window, the rogue may dodge both bites or neither of them, so the real number is uncertain. With only one wolf, the average would be 4.

# Button

```rust
ready && attackers > 1.0
```

The rogue presses the button for Evasion when this line is true. `ready` is yes if the cooldown is over, which is the wait until the spell is possible again. The sign `&&` means “and”, and `>` means “more than”. So there have to be at least two attackers.

## Pair

If both wolves are there from the opening, which is the beginning of the fight, they are a pair. The rogue can then press at once, as long as Evasion is ready.

## Add

An add is another enemy who joins a fight that has already begun. The line becomes true only with its arrival. A press before that is too early, because a part of the window passes with a single attacker.

## Spellcaster

An enemy who attacks with spells is not counted, because Evasion does not work against them. With one wolf and one spellcaster, `attackers` is 1, and the line is false.

## Log

The log is the record of the fight, and the attackers can be counted from it. If it contains an attack of an unknown kind, this may not have been a swing. Whoever counts it all the same gets too many attackers. The line can then be true although only one enemy is striking.

# Emergency

An emergency is a fight in which even a lone attacker is dangerous, because its next blow could mean the rogue's [death](/game/fight/death). The line for the button is false here, since there is only one attacker. But a dodge could still save the rogue.

## Separate rule

For this reason, the emergency has a separate rule. It does not look at the number of attackers but at the rogue's [health](/game/health).

## Routine fight

A routine fight against one enemy is not an emergency. If the rogue presses the button there, the cooldown is wasted. Evasion may then not be ready when a second attacker comes or a blow could be lethal.
