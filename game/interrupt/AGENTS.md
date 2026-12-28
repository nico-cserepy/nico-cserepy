An interrupt is an action in a [fight](/game/fight) in a [game](/game) that stops an [enemy's](/game/enemy) [cast](/game/cast) and then blocks every [spell](/game/spell) of the same kind, such as fire, for some seconds.

# Dictionary

In the dictionary, to interrupt something is to [break its continuity](https://www.merriam-webster.com/dictionary/interrupt). An interrupt can also be a [signal to a computer](https://en.wiktionary.org/wiki/interrupt), which is not meant.

Here an interrupt breaks off a cast, and a school lockout follows. A school is a group of spells, such as fire or frost. During the lockout, the enemy cannot use the school of the stopped spell.

## Neighbor

*Stun* is a neighbor of the word. A stun stops all the actions of an enemy and not only the cast, but it locks out no school.

# Etymology

*Interrupt* goes back to the Latin words [*inter* and *rumpere*](https://en.wiktionary.org/wiki/interrupt), which mean *between* and *to break*.

# Usage

Other people use the word as well, and not all of them think of a fight.

## Games

Players of World of Warcraft call an action an interrupt if it stops a cast and [locks out the school](https://warcraft.wiki.gg/wiki/Interrupt). This is the meaning here.

## Linux

In Linux, an interrupt is a signal from the hardware, and a part of the program called a [handler](https://www.kernel.org/doc/html/latest/core-api/genericirq.html) responds to it. This is another meaning, because nobody is casting a spell.

## Conversation

In a conversation, somebody can [interrupt a speaker](https://dictionary.cambridge.org/dictionary/english/interrupt) who has not finished yet. This is close to the meaning here, because something is broken off before its end. But no lockout follows.

# Kick

Kick is the interrupt in the example. The [hero](/game/hero) is a rogue, who fights at close range, and the enemy is a mage, who casts spells. Kick stops the spell that the mage is casting and locks out its school.

## World of Warcraft

The spells in this text come from World of Warcraft, in the version called Forever. Kick has several ranks there, which are weaker and stronger versions of it. The example uses the [first rank](https://zephras.com/forever/enUS/spell/1766).

## Melee

Kick is a melee action, so it only reaches an enemy at close range. The rogue has to be there before the cast ends.

# Fireball

Fireball is the spell that the enemy mage casts, here in its [fourth rank](https://zephras.com/forever/enUS/spell/3140). The cast takes 3.0 seconds. It starts at second 0.0, so without an interrupt it ends at second 3.0.

## Before

Before the start there is no cast, so a kick has nothing to stop.

## During

If the kick lands during the cast, there is no Fireball.

## After

After the end of the cast, a kick is too late.

# Button

```rust
delay <= remainder && remainder <= delay + margin
```

The rogue should press the button for Kick when this line is true. `remainder` is how many seconds of the cast are left, `delay` is the time from the press to the impact of the kick, and `margin` is a small reserve. The sign `<=` means “at most”, and `&&` means “and”.

The first half of the line makes sure that the kick still lands in time. The second half makes sure that the rogue does not press earlier than necessary.

## Model

A model is a simplified fight that can be calculated. In this one, the delay is 0.2 seconds and the margin is 0.1 seconds. Both numbers are assumed and not measured. If the kick lands at the very moment when the cast ends, the model counts the kick first.

## Remainder

```rust
delay + margin
```

This is the remainder at the earliest press that the button allows. Here it is 0.3 seconds.

## Press

```rust
cast - remainder
```

The press is the second at which the rogue presses the button. The model takes the earliest one. With a cast of 3.0 seconds and a remainder of 0.3 seconds, that is second 2.7.

## Before the kick

The rogue does not have to stand idle until the press. There is time for another action.

# Lockout

The lockout starts with the impact of the kick and not with the press. After Kick, it lasts [5.0 seconds](https://zephras.com/forever/enUS/spell/1766). Fireball belongs to the school of fire, so the mage cannot cast any fire spell during this time.

## Way out

The lockout holds for one school only. The mage can still cast a frost spell or strike a blow.

# Lost time

```rust
progress + lockout
```

The lost time is how many seconds pass from the start of the stopped Fireball until the mage can start the next one. `progress` is the time that the mage has already spent on the cast. With a progress of 2.9 seconds and a lockout of 5.0 seconds, the lost time is 7.9 seconds.

## Progress

```rust
press + delay
```

The progress ends with the impact of the kick. The press is at second 2.7 and the delay is 0.2 seconds, so the kick lands at second 2.9. A later impact costs the mage more time, as long as it still comes before the end of the cast.

## Steady caster

The lost time is calculated for a steady caster. This is an enemy who casts no other spell and starts the next Fireball as soon as the lockout is over. A mage who takes a way out loses less.

# Next kick

```rust
press + cooldown
```

The cooldown is the wait until the same spell is possible again. For Kick, it is 10.0 seconds, and the model counts it from the press. After a press at second 2.7, the next kick is possible at second 12.7.

## Later start

If the rogue presses later, the cooldown also starts later. So waiting has a price: over a long fight, fewer interrupts are possible.

# Earth Shock

Earth Shock is the interrupt of the shaman, another kind of hero. In its [first rank](https://zephras.com/forever/enUS/spell/8042), it has a lockout of 2.0 seconds and a cooldown of 6.0 seconds. So it locks out the school for a shorter time than Kick, but it is possible again sooner.

## Damage

Earth Shock also does [damage](/game/damage), even to an idle enemy who is not casting anything.

# Counterspell

Counterspell is the interrupt of the [mage](https://zephras.com/forever/enUS/spell/2139). Its lockout lasts 10.0 seconds, and its cooldown is 30.0 seconds. Both are longer than those of Kick.

## Early press

If the mage presses the button early in the enemy's cast, Counterspell also returns earlier.

# Stun

A stunned enemy cannot do anything, so a stun also stops a cast. It can be a substitute if no interrupt is ready. But there is no lockout, so the enemy can start the same spell again as soon as the stun is over.

# Cover

Cover is something that blocks the sight between the hero and the enemy, such as a wall or a pillar. If the hero is behind it when the cast ends, the cast fails. So cover is a substitute, too, and it brings no lockout either. The text on the [position](/game/position) tells more about it.
