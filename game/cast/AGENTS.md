A cast is a single use of a spell by a [hero](/game/hero) or an [enemy](/game/enemy) in a [game](/game).

# Dictionary

In the dictionary, to cast can mean [to use a spell](https://en.wiktionary.org/wiki/cast), and this is the sense chosen here. It can also mean [to throw](https://en.wiktionary.org/wiki/cast). A cast can be [the hard cover around a broken bone](https://dictionary.cambridge.org/dictionary/english/cast), which is made of plaster, or [all the actors in a play](https://dictionary.cambridge.org/dictionary/english/cast). These other senses are not meant.

# Etymology

*Cast* goes back to an [Old Norse word](https://en.wiktionary.org/wiki/cast) that means *to throw*.

# Usage

Other people use the word as well, and they mean something else by it.

## Fishing

In [fly fishing](https://en.wikipedia.org/wiki/Fly_fishing), a cast is a throw of the line. This is close to the origin of the word, but there is no spell.

## Theatre

In the theatre, [casting](https://en.wikipedia.org/wiki/Casting_(performing_arts)) is the choice of the actors for a play. This is another sense, because the word stands for people and their roles.

## Programming

In programming, a cast turns a value of one type into a value of another. This is a kind of [type conversion](https://en.wikipedia.org/wiki/Type_conversion), for example from a whole number to one with a decimal point. It is another sense, too.

# Spell use

The example is a mage who uses a frost spell in a [fight](/game/fight) against a wolf. Each use counts as one cast. If the mage uses the same spell three times, that makes three casts.

## Cast time

The cast time runs from the start of the spell to its release, the moment when the mage lets it go. For the frost spell, it is 2.0 seconds. A bar shows the progress.

## Second sense

The word has a second sense here, which is this duration. A spell “with a cast of 2.0 seconds” is one that has a cast time of 2.0 seconds.

## Instant

An instant spell has a cast time of zero. Its use is still a cast.

## Same sheet

A character sheet lists what somebody in the fight can do. The hero's sheet and the enemy's have the same entries, and the cast is one of them. So the word means the same on both sides.

## Potion

A potion is not a spell. Whoever drinks one uses it, but this use is not a cast.

# Movement

The mage has to stand still during the cast time. A single step cancels the cast. Instant spells are the exception, because they are possible while moving.

## Target

The target has to be in range and in sight twice, at the start of the cast and at its finish.

## Enemy

The same holds for an enemy who casts. If the hero is out of sight at the finish, the enemy's cast fails, and the enemy has to come closer. The text about the [position](/game/position) shows how a hero makes use of this.

# Pushback

```rust
min(end + delay, now + length)
```

Pushback means that a direct hit moves the end of a cast to a later time. The line says at which second the cast ends after the hit. `end` is the scheduled end, `delay` is how many seconds a hit adds, `now` is the second of the hit, and `length` is the full cast time.

## Hypothetical hit

The frost spell has a length of 2.0 seconds, and its scheduled end is second 2.0. Suppose that a hit lands at second 0.3. With a delay of 0.5 seconds, the end would move to second 2.5. But from the hit on, the cast never takes longer than its full length, so it ends at second 2.3.

## Shield

A shield can take damage in place of the mage. Then only the remainder of the hit, which gets through the shield, causes pushback.

## Talent

A [talent](/game/talent) is a lasting gain that the hero gets for a point. It can change the delay.

# Channel

```rust
max(0.0, remaining - loss)
```

A channel is a spell that the mage holds. It works in ticks, one after another, while the target is in range. A direct hit makes it shorter, and the line says how many seconds are left after the hit. `remaining` is what was left before, and `loss` is what the hit takes away.

## Direct hit

The loss is a quarter of the full duration. For a channel of 4.0 seconds, that is 1.0 second. If the hit lands when 2.0 seconds remain, 1.0 second is left. The result is never below zero: if less than the loss remains, the channel is over.

## Cancellation

Two things cancel a channel. One is a movement of the mage. The other is the exit of the target from the range.

# Button

```rust
ready && rule
```

A press of the button starts the cast if this line is true. `ready` says whether the spell can be used at this moment, and `rule` says whether it should be. The sign `&&` means “and”, so both have to be true.

## Repeat

The button can be pressed again and again. A press before the spell is ready starts nothing, so an early press does no harm.

## Rule

A rule can look at the distance, for example at how far away the wolf is. It belongs to a [policy](/agents/policy), which says in advance what to do. The [principal](/agents/principal) decides on it before the fight and not at each press.

# Log

The log is the record of the fight. For each decision, it holds the rule and the state, which is the situation at that moment.

## Idle moments

The log also holds the idle moments, in which nobody starts a cast. Without them, nobody could see later that a cast was left out.

## Afterthought

The rule has to be there in advance. A reason that somebody finds only after the cast is an afterthought and not a rule.

## Replay

The replay goes through the log and calculates the line of the button again for each moment, from the readiness and the rule. Then it compares the result with what happened. If the line is true and there was no cast, this is an omission. If it is false and there was a cast, the cast broke the line.
