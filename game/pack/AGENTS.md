A pack is a group of [enemies](/game/enemy) in a [game](/game) who help each other: if one of them is struck, it calls, and the others who hear the call join the [fight](/game/fight).

# Dictionary

In the dictionary, a pack can be [a load, a set of cards or a group of animals](https://en.wiktionary.org/wiki/pack). The nearest sense is that of [animals that hunt together](https://www.merriam-webster.com/dictionary/pack). Here the members are enemies in a game, and they need not be animals. The load and the cards are not meant.

## Neighbor

*Group* is a neighbor of the word. The enemies in a group may be mere neighbors, who only stand close to each other. In a pack, they also help each other.

# Etymology

*Pack* goes back to the Middle English [*pak*](https://en.wiktionary.org/wiki/pack#Etymology_1), which meant *bundle*.

# Usage

Other people use the word as well, and not all of them mean a group that helps its members.

## Transport

In transport, a [pack animal](https://en.wikipedia.org/wiki/Pack_animal) is an animal that carries a load. This is another meaning, because the pack is the load and not a group.

## Zoology

In zoology, a [pack hunter](https://en.wikipedia.org/wiki/Pack_hunter) is an animal that cooperates with others in the hunt. This comes closest to the meaning here, but these animals are not enemies in a game.

## Git

In [Git](/git), a program that records versions, a pack is a file that holds [many objects](https://git-scm.com/docs/gitformat-pack). Objects are the pieces that Git stores. This is another meaning, because they only lie together and do not help each other.

# Call

The call is how a struck enemy asks the others for help. It directs them at the attacker, which is the [hero](/game/hero) if the hero has struck the enemy.

## Alarm

An enemy can also raise the alarm when it flees. This is a call, too.

# Answer

```rust
ally && apart < hears
```

Another enemy answers the call if this line is true. `ally` means that it is willing to help the caller. `apart` is how far it is from the caller, and `hears` is how far the call reaches. The sign `&&` means “and”, so both parts have to be true.

## Neighbor

An enemy that stands close by but is not an ally is only a neighbor. It does not help, even if it hears the call.

## Boundary

The sign `<` means “less than”. So an enemy that stands exactly at the boundary of the call is outside and does not answer.

# Arrival

```rust
notice || answer
```

Another enemy arrives at the fight if this line is true. `notice` means that it has noticed the hero by itself, which players call aggro. `answer` is the result of the line above. The sign `||` means “or”, so one of the two is enough.

## Once

Both can be true of the same enemy, because it can notice the hero and also hear the call. It still arrives only once.

# Alone

```rust
company == 0.0
```

The enemy that the hero wants to attack is alone if this line is true. `company` is how many different enemies would arrive in addition to it. Each of them counts once, even if it has two reasons to come.

## Before the first blow

The question has to be answered before the first blow. After it, the struck enemy calls, and it is too late to choose another moment.

# Lure

With a lure, the hero brings an enemy to another place before the attack. This place is outside the earshot of the others, so none of them answers when the enemy calls.

## Patrol

A patrol is an enemy, or several, walking along a route, so its [position](/game/position) changes. A place that was out of its earshot a moment ago may no longer be.

## Recheck

For this reason, the hero checks again immediately before the attack whether the enemy is alone.
