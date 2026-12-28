A position in a [game](/game) is the place where a [hero](/game/hero) or an [enemy](/game/enemy) is at a given moment.

# Etymology

*Position* goes back to the Latin [*positio*](https://en.wiktionary.org/wiki/position), which means *placement*. Today the word has more than one sense.

# Dictionary

In the dictionary, a position can be an [opinion](https://www.merriam-webster.com/dictionary/position) that somebody holds. It can also be a [place](https://en.wiktionary.org/wiki/position), and this is the sense chosen here. The opinion is not meant.

## Distance

*Distance* is a neighbor of the word. A position belongs to one hero or one enemy alone, but a distance always lies between two positions.

# Usage

Other people use the word for a place as well, but not always for the place of a single thing.

## Physics

In physics, a position is stated relative to a [reference frame](https://openstax.org/books/university-physics-volume-1/pages/3-1-position-displacement-and-average-velocity), which says from where the place is measured. This is close to the meaning here, but it does not need a game.

## Chess

In chess, a position is the state of the whole game. It includes [the pieces, the turn and the possible moves](https://en.wikipedia.org/wiki/Threefold_repetition). This is a wider meaning, because it is not about one piece alone.

## Rust

In the programming language Rust, `position` searches a series of items for the [first match](https://doc.rust-lang.org/std/iter/trait.Iterator.html) and gives its index. The index is a number that says where in the series the item stands. This is another meaning, because the place is only a place in an order.

# Hunter

The example is a [hunter](/game/hunter), a hero who shoots with a bow, in a [fight](/game/fight) against one opponent. The opponent is the target of the shots. The game is World of Warcraft, in the version called Forever.

## Aimed Shot

The hunter uses Aimed Shot, here in its [first rank](https://zephras.com/forever/enUS/spell/19434). The [cast](/game/cast), which is the time from the start of the shot to its finish, takes 2.0 seconds. The cooldown, the wait until the same shot is possible again, is 6.0 seconds.

# Shot

```rust
reach && sight && (standstill || cast == 0.0)
```

The positions allow a shot if this line is true. `reach` says whether the target is at a distance that suits the bow. `sight` says whether the view of the target is free, and `standstill` whether the hunter stands still. The sign `&&` means “and”, `||` means “or”, and `==` means “is equal to”.

## Standstill

Aimed Shot has a cast of 2.0 seconds and not of zero. So the hunter has to stand still for it.

## Moving

A shot with a cast of 0.0 seconds is an instant shot. It is also possible while the hunter is moving.

## Ready

The line does not contain the cooldown. A shot is ready when its cooldown is finished, and this has to be true as well. In the line itself, `reach` and `sight` are still open.

# Bow

```rust
nearest <= distance && distance <= farthest
```

This line gives `reach`. `distance` is how far the target is from the hunter. For Aimed Shot, the [range](https://zephras.com/forever/enUS/spell/19434) begins at 8.0 yards, which is `nearest`, and ends at 35.0 yards, which is `farthest`. The sign `<=` means “at most”, so both edges are still in reach.

## Model

A model is a simplified fight that can be calculated. In this one, targets are points, so their size does not count.

## Start

At the start of the cast, the target has to be within the range. In the model, the same holds at the finish. In between, the target can move.

## Approach

```rust
nearest + speed * cast
```

If the target runs towards the hunter during the whole cast, this is the smallest distance at the start that is enough. `speed` is how far a [running target](https://warcraft.wiki.gg/wiki/Movement) gets in one second, here 7.0 yards. In 2.0 seconds that makes 14.0 yards, so the result is 22.0 yards.

## Retreat

```rust
farthest - speed * cast
```

If the target runs away during the whole cast, this is the greatest distance at the start that still works. The result is 21.0 yards.

## Both directions

To be safe in both directions, the distance would have to be at least 22.0 yards and at most 21.0 yards. There is no such distance. This settles `reach`, but not yet `sight`.

# Pillar

A pillar is cover, which is something that blocks the sight. It does so for both sides: the hunter does not see the target, and the target does not see the hunter. Cover has no cooldown, so it can be used again and again.

## Two moments

In the model, Aimed Shot needs the sight at the same two moments as the range, at the start and at the finish. This rule is meant for this shot only. A target that goes behind the pillar and returns before the finish is visible again, so the cover has not stopped the shot.

## Interrupt

An [interrupt](/game/interrupt) is an action that stops a cast and then blocks every [spell](/game/spell) of the same kind for some seconds. This block is called a lockout. For the target, the pillar can be a substitute, but it brings no lockout. The interrupt has a separate cooldown, which the cover does not touch.

## Way

```rust
speed * cast
```

This is the longest way to the pillar that the target can cover during the cast, here 14.0 yards. At this distance there is a tie: the target arrives at the very moment when the cast ends. The model counts the cover first, so the shot fails. The line assumes that the target has the whole cast for its run.

# Dash

```rust
way <= speed * remainder
```

A dash is a run of the target before the cast ends. If this line is true, the target reaches the cover in time. `way` is the distance from the target to the cover, and `remainder` is how many seconds of the cast are left.

## Remainder

At the start of the cast, the remainder is the full cast of 2.0 seconds. The line then gives the same 14.0 yards as above. The later the target sets off, the shorter the way has to be.

## Model

In the model, the dash starts immediately, without a delay. In a tie, the cover comes first here, too. But a target can also spoil the shot without any cover, by changing the distance.

## Approach

```rust
(distance - speed * remainder).abs()
```

This is the distance at the finish if the target runs straight at the hunter. The target may run past the hunter, and then the subtraction gives a number below zero. `.abs()` removes the minus sign, because a distance is never negative.

With the full cast, a target that starts at 22.0 yards ends at 8.0 yards. This is the nearest edge, so it is still in reach.

## Blind spot

The blind spot is the area in which a target is too close for the bow. A target that starts at the nearest edge, at 8.0 yards, runs past the hunter and ends 6.0 yards away. It is then in the blind spot, and the shot fails.

## Retreat

```rust
distance + speed * remainder
```

This is the distance at the finish if the target runs away. With the full cast, the upper limit for the start is 21.0 yards, because the target then ends at 35.0 yards, the farthest edge. If it starts farther away, it gets out of reach. In every dash, it is the target that chooses the way.

# Lure

With a lure, the hero gets enemies to come to a place that the hero has chosen.

## Corner

A corner is cover, just like the pillar. Casters are enemies who cast spells, and for this they need a [line of sight](https://warcraft.wiki.gg/wiki/Line_of_Sight) to the hero. If the hero goes behind the corner, a group of casters has to come closer.

## Group

When the group has come together around the corner, an area spell can hit all of it. This is a spell that works on a whole area and not on a single target.

## Patrol

A patrol is an enemy that walks along a route. With a lure, the hero can move the fight away from this route and so avoid the patrol.
