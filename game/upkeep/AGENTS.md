Upkeep in a [game](/game) is the repeated [cast](/game/cast) of a lasting [spell](/game/spell) whenever it has ended or is about to end, so that it stays active.

# Dictionary

In the dictionary, upkeep is [maintenance](https://en.wiktionary.org/wiki/upkeep), the work of keeping something in good condition. This is the sense meant here, and the thing that is kept is a spell. Upkeep can also be [the cost](https://dictionary.cambridge.org/dictionary/english/upkeep) of this work. The cost is not meant.

# Etymology

*Upkeep* is made up of [*up* and *keep*](https://en.wiktionary.org/wiki/upkeep). The same two words, in reverse order, stand in *to keep something up*.

# Usage

Other people use the word for things that wear out or break, and not for spells.

## Railway

The upkeep of a railway includes the [inspection of the track](https://en.wikipedia.org/wiki/Maintenance_of_way). This is close to the meaning here, because the hero also has to look again and again whether something needs to be done.

## Machines

The upkeep of machines is often [prevention](https://en.wikipedia.org/wiki/Maintenance_(technical)): the work is done before anything breaks. This is close to the meaning here, too, because a spell can be renewed before it ends.

## House

The upkeep of a house is its [maintenance](https://en.wikipedia.org/wiki/Home_repair). This is a wider meaning, because a house does not end at a fixed moment, as a spell does.

# Strength

The example is a strength spell. A [hero](/game/hero) casts it once, and it stays active for a while. Such a spell is called a lasting spell.

## Blow

As long as the spell is active, each of the hero's blows gets a bonus, so it is stronger than without the spell.

## Duration

The duration is how long the spell stays active after a cast. Its end is called the expiry. From then on, the bonus is gone.

## Enemy

An [enemy](/game/enemy) can keep up a lasting spell as well. The character sheet, which lists what a character can do, is of the same kind for both sides. So the same lines apply to both.

## Repair

A [repair](/game/repair) is something different. It gives worn equipment back what it has lost. Upkeep renews a spell, and a spell does not wear out but ends.

# Button

```rust
able && missing
```

The button casts the strength spell if this line is true. The sign `&&` means “and”, so both parts have to be true. The answer to this line is called `upkeep`, too.

## Able

`able` says whether the hero can cast the spell now. For this, the spell has to be ready, and the hero needs enough mana, the power that spells use up.

## Missing

```rust
remaining == 0.0
```

`missing` says whether the spell is not active. `remaining` is how many seconds it will still last. The sign `==` asks whether two numbers are equal, so the spell is missing when no time is left.

## Instant

An instant spell has no cast time. The hero can wait for the expiry and renew the spell at that moment, so this line is enough.

# Choice

The [principal](/agents/principal), who is the player here, chooses the desired spell. The choice is a [policy](/agents/policy), a rule that says in advance what to do. So the hero renews the strength spell each time without a new question.

## Unwanted spell

A spell that the principal does not want is not renewed. The hero lets it lapse, which means that it ends and stays away.

## Early renewal

An early renewal is a waste, because the old spell would still have been active without it.

# Gap

```rust
able && remaining <= lead
```

A gap is the time between the expiry and the moment when the renewed spell is active. If the strength spell has a cast time, the hero cannot wait for the expiry without a gap. This line says when to start instead. The sign `<=` means “at most”.

## Lead

`lead` is how many seconds before the expiry the hero starts the cast. It is as long as the cast time. With a cast of 2.0 seconds, the lead is 2.0 seconds, too.

## Remaining

If the old spell has 2.0 seconds remaining, the line is true, and the hero starts. This is not a wasteful early renewal, because the cast needs exactly this time.

## Continuous spell

The new spell becomes active at the moment when the old one ends. So the renewal makes the spell continuous, and no blow is without the bonus.

## Late start

If the hero starts later, the old spell ends during the cast. Then there is an interruption, and the bonus is missing until the cast is finished.

# Replacement

Two spells are exclusive if only one of them can be active at a time. The cast of one then replaces the other.

## Conflict

If the hero is to keep up two exclusive spells, there is a conflict. Each cast makes the other spell missing, so the button casts that one next. The result is a repeated swap, and it never ends with both spells active. So only one of the two can be the desired spell.

## Dispel

An enemy can also remove the strength spell before its expiry. This is called a dispel. Then the spell is missing, and the hero casts it again as soon as `able` is true.

# Animal form

```rust
upkeep && pulled
```

A druid is a hero who can take on the form of an animal, such as a bear. The form can be kept up like a lasting spell. The druid takes it on if this line is true.

## Upkeep

`upkeep` is the answer to the line of the button. Here it says whether the druid can take on the form and does not have it yet.

## Pulled

```rust
foes > 0.0
```

`pulled` says whether the druid is under attack. `foes` is the number of enemies who are attacking at the moment. The sign `>` means “more than”, so a single attacker is enough.

## Policy

The policy is to have the form in a [fight](/game/fight). Without an attacker, `pulled` is false, so the druid does not take on the form, even if it is missing.
