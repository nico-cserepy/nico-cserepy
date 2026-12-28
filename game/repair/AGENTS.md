A repair in a [game](/game) is a service in which a smith takes a [hero's](/game/hero) coins and gives worn equipment back its full durability, which is how much wear it can take before it breaks.

# Dictionary

In the dictionary, a repair can be [the mending of a thing, or the condition it is in](https://en.wiktionary.org/wiki/repair), as in *a house in good repair*. To repair something is to [restore it to a sound state](https://www.merriam-webster.com/dictionary/repair). This restoring is the sense meant here, and the condition is not.

## Neighbor

*Maintenance* is a neighbor of the word. Maintenance is prevention, so it comes before the damage, and a repair comes after it.

# Etymology

*Repair* goes back to the Latin [*reparo*](https://en.wiktionary.org/wiki/repair#Etymology_1), which means *to renew*.

# Usage

Other people use the word as well, and most of them do not think of a smith.

## Cells

In biology, a cell repairs [damage to its DNA](https://en.wikipedia.org/wiki/DNA_repair). This is restoring, too, but the cell does it itself and nobody pays.

## Ownership

Some people demand a [right to repair](https://en.wikipedia.org/wiki/Right_to_repair) for the owners of things. The owners need spare parts for this. Here, too, something is restored, but the question is who may do it.

## Machinery

Machines get service, which belongs to their [maintenance](https://en.wikipedia.org/wiki/Maintenance). This is a wider meaning, because a machine can get service before anything is broken.

# Smith

The smith does the repair, and the hero pays for it from the [purse](/game/purse). Afterwards the worn equipment has its full durability again. In the example, the hero fights with a weapon and also wears armor. Both are worn.

# Wear

Wear is the loss of durability. A worn weapon still does its full damage as long as it is not broken, so the damage does not warn the hero.

## Breakage

A broken weapon does no damage at all.

## Before shopping

Before shopping, the hero looks at two things: how much durability the equipment has left, and what its repair costs. The coins for the repair are then not spent on something else.

# Earnings

Loot is what the hero takes from defeated enemies, and it pays for the next repair. So a repair also protects the income from which later repairs are paid.

## Essential item

The essential item is the piece of equipment on which the earnings depend most. For a weapon user, such as the hero in the example, it is the weapon. If it breaks, it does no damage and helps to win no loot.

# Spellcaster

A spellcaster fights with spells, and casting a spell causes no wear. For a spellcaster, the essential item is the armor and not the weapon.

# Payment

```rust
able && paid
```

The payment for a repair is possible if this line is true. The sign `&&` means “and”, so both parts have to be true. `able` says whether the hero can use the repair button, with which the repair is ordered.

## Paid

```rust
price <= money
```

`paid` says whether the coins are enough. `price` is what the smith asks for the repair, and `money` is what the purse holds. The sign `<=` means “at most”, so a purse with exactly the price is enough.

# Priority

```rust
first || whole
```

The priority says whether a repair may be paid for now, or whether another has to come before it. The sign `||` means “or”, so one true part is enough. `first` says whether the payment is for the essential item. `whole` says whether the essential item already has its full durability.

## Weapon before armor

The weapon in the example is worn. If the hero wants to pay for the armor now, both parts are false, so the answer is no. For the weapon, `first` is true, so the answer is yes. Once the weapon has its full durability, `whole` is true, and the armor may follow.

## Other repairs

All other repairs are paid from the coins that remain after the essential item.
