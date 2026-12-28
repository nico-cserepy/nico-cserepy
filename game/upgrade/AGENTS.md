An upgrade is a new piece of equipment that is better for the [hero](/game/hero) of a [game](/game) than the old piece it replaces.

# Dictionary

In the dictionary, an upgrade can be [an upward slope, an improvement or a replacement](https://en.wiktionary.org/wiki/upgrade). Here it is an [improvement](https://www.merriam-webster.com/dictionary/upgrade), and the thing that is improved is the hero's equipment. The slope is not meant.

## Neighbor

*Replacement* is a neighbor of the word. A replacement can be of equal quality, such as a new sword that is just like the old one. An upgrade has to be better.

# Etymology

*Upgrade* is made up of [*up* and *grade*](https://en.wiktionary.org/wiki/upgrade#Etymology), and *grade* means a slope here. So the word first spoke of a way that goes uphill.

# Usage

Other people use the word as well, and most of them do not mean the equipment of a hero.

## Software

In software, an upgrade is the step to a [new release](https://ubuntu.com/server/docs/how-to/software/upgrade-your-release), which is a newer version of a program or a whole system. Here, too, something new replaces something old. But it is a different meaning, because there is no hero who wears it.

## Air travel

In air travel, an upgrade is a [better seat](https://en.wikipedia.org/wiki/Frequent-flyer_program) than the one that the passenger has booked. This is another meaning, too, because a seat is not equipment.

## Games

In some games, an upgrade is something that a player [unlocks](https://en.wikipedia.org/wiki/Technology_tree), which means that it becomes available. This is a wider meaning, because it need not be a piece of equipment.

# Equipment

The example is a hero who [fights](/game/fight) with a weapon and wears old gear, which is another word for equipment. Each piece has a slot, the place on the hero where it belongs. A new piece replaces the old one in the same slot, so the two are compared with each other.

## Item level

The item level is a number that the game gives to a piece, and the rarity says how seldom the piece is found. Both are unreliable signs. A piece with a higher level or a greater rarity need not be an upgrade.

# Wear

```rust
able && fit && better && paid
```

This line says whether the hero should wear the new piece. The sign `&&` means “and”, so all four answers have to be yes. For a hero who fights with a weapon, it is the first test. `better` and `paid` have their own headings below.

## Able

`able` says whether the hero can equip the piece, which means to put it on. The equip button in the game shows this.

## Fit

```rust
wearable == 1.0
```

`fit` says whether the piece is made for this hero. `wearable` depends on three things: the hero's class, which is the kind of hero, the level and the skill. It is 1 if they allow the piece. The sign `==` asks whether two numbers are equal.

# Better

```rust
sturdier || sharper
```

The new piece is better if it protects more or does more damage. The sign `||` means “or”, so one yes is enough. `sharper` has its own heading below.

## Sturdier

```rust
protection > defense
```

`protection` is how much the new armor protects the hero, and `defense` is how much the old armor does. The new armor has to protect more. If both protect equally well, the answer is no.

## Screen

The line for `better` is a screen, a quick test that comes before a thorough one. It is meant for a hero who fights with a weapon.

# Sharper

```rust
output > hurdle
```

`output` is the damage that the new weapon does per second. It has to be greater than the hurdle.

## Hurdle

```rust
margin * equipped
```

`equipped` is the damage that the old weapon does per second. The margin raises this number or leaves it as it is, and the result is the hurdle for the new weapon.

# Margin

```rust
select(1.15, 1.0, free)
```

The margin is 1.0 if the new weapon is free, and otherwise it is 1.15. So a weapon that costs something has to do over 15 percent more damage than the old one. For a free weapon, any extra damage is enough.

## Free

```rust
price == 0.0
```

A piece is free if its price is zero. This is so with loot, which the hero takes from a defeated [enemy](/game/enemy).

## Policy

The margin is a [policy](/agents/policy), a rule that says in advance what to do. It sets a strict threshold for every weapon that has to be paid for, so the hero does not decide anew each time.

# Price

The price is how many coins the smith wants for the new piece.

# Paid

```rust
price <= money
```

`paid` says whether the hero can pay for the piece. `money` is what the [purse](/game/purse) holds, and `<=` means “at most”. A free piece always passes, because its price is zero.

## Before payment

The question is asked before the payment. Afterwards the coins are gone from the purse, and the line would compare the price with what is left.

# Trial

In a trial, the hero fights with the old piece and with the new one, against the same enemies and for the same time. The weapon with more total damage is the better one.

## Armor

Armor is not there to do damage. So a trial of armor looks at the hero's survival.

## Spellcaster

A spellcaster is a hero who fights with spells. The swing of the weapon, which is the blow itself, has little weight here. What matters is the spell bonus, which is what the weapon adds to the spells.

## Precedence

The trial takes precedence over the screen. If the two disagree, the trial counts.

# Purchase

```rust
paid && with < without
```

This line says whether the hero should buy the piece. `with` is how many seconds the hero needs to the goal with the piece, and `without` is how many it takes without it. Both stand for the fastest finish. The hero buys if the purse is full enough and the finish comes sooner.

## Equal start

Both ways begin alike and have the same goal. Otherwise the difference would not come from the piece alone.

## Alternative

Whoever does not buy the piece can use the coins for other purchases. `without` includes them. So the piece has to bring the hero to the goal sooner than anything else that the same coins could buy.

## Worth

The [worth](/game/worth) of the piece is the number of seconds that it saves. A piece can be better than the old one and still not be worth buying.
