A talent is a lasting gain for the [hero](/game/hero) of a [game](/game) that is paid for with a point from a level.

# Dictionary

In the dictionary, a talent is a [gift, or a performer](https://en.wiktionary.org/wiki/talent) who has one. It can also be a [special aptitude](https://www.merriam-webster.com/dictionary/talent), which means that somebody is unusually good at something. These senses are not meant. Here a talent is something that the hero gets for a point.

## Neighbor

*Skill* is a neighbor of the word. A skill comes from practice. A talent in the ordinary sense is a gift, and a talent here is paid for with a point.

# Etymology

*Talent* goes back to the [Greek *talanton*](https://en.wiktionary.org/wiki/talent#Etymology), which stood for a pair of scales, then for a weight and for a sum of money.

# Usage

Other people use the word as well, and not all of them mean the same by it.

## Parable

In the [Parable of the Talents](https://en.wikipedia.org/wiki/Parable_of_the_Talents), a talent is a sum of money. This is another sense of the word, although a talent here has a price, too.

## Entertainment

In entertainment, the talent is the performers, and a [talent agent](https://en.wikipedia.org/wiki/Talent_agent) acts for them. This is another sense, because there the talent is a person.

## Games

In games, a [skill tree](https://en.wikipedia.org/wiki/Glossary_of_video_game_terms) shows what a player can get for points. This comes closest to the meaning here, even though the name says *skill*.

# Level

A level is a step on the hero's way. When the hero reaches one, the award is a point, which can be spent on a talent.

## Lasting gain

The example is a talent that makes one of the hero's spells stronger. The gain is lasting: the spell is stronger in the next [fight](/game/fight) and in every fight after it.

# Tree

The talents of a hero form a tree, in which one talent can lead to another. The points are limited, so a point that is spent on one talent is missing for the others.

## Prerequisite

A talent can have a prerequisite. This is an earlier talent in the tree, which the hero needs first. Until then, the later talent is locked.

## Rank

A rank is a step within one talent. With a further rank of the talent in the example, the spell becomes stronger again. The number of ranks has a limit, and at the limit the talent takes no more points.

# Choice

```rust
able && spare
```

This line says whether the hero can take a talent now. `able` is yes if the tree allows the next rank of the talent. `spare` is yes if there is a point for it. The sign `&&` means “and”, so both have to be yes.

## Spare

```rust
unspent == 1.0
```

`unspent` is a flag, a number that only shows whether something is the case. It is 1.0 if the hero has a point that is not spent yet. The sign `==` means “is equal to”, so the line is true exactly then.

## First available

The hero goes through the talents in the agreed order and takes the first one that is available. A locked talent is skipped, so the point does not have to wait for it.

# Order

The order says which talent comes first and which comes later. It is a plan, and it is made before play begins.

## Agreement

The [principal](/agents/principal) and the agent agree on the order. So the agent does not decide alone what the hero becomes good at.

## Remaining fights

A talent helps only in the fights that are still to come. The earlier the hero takes it, the more fights remain in which it brings a benefit. So the same talents in another order can bring more or less.

## Next level

The order is not fixed forever. At the next level it can be revised.

# Timing

The hero spends a point immediately, before the next fight.

## Delay

A delay costs something, even if the point itself is not lost. If the hero fights with an unspent point, the spell in the example is not yet stronger in that fight. This benefit is lost, because the fight does not come again.
