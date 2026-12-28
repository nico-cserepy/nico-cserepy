Leveling is a series of [fights](/game/fight) in a [game](/game) in which a [hero](/game/hero) collects experience until the next level is reached.

# Etymology

*Leveling* comes from *level*, and this word goes back to the Latin [*libella*](https://en.wiktionary.org/wiki/level), which means *little balance*, a small pair of scales. There is no hero in it yet, so the origin alone does not say what the word means today.

# Dictionary

In the dictionary, leveling is [making something level](https://en.wiktionary.org/wiki/leveling). It can also be the [measurement of heights](https://www.merriam-webster.com/dictionary/leveling). These two senses are not meant.

A level can also be a step, and to [level up](https://en.wiktionary.org/wiki/level_up) means to gain such a step. This comes closest to the sense here. But leveling up is the gain itself, and leveling is the whole process that leads to it. Not everybody who uses the word means this process.

# Usage

## Surveying

Surveying is the measurement of land. There, [levelling](https://en.wikipedia.org/wiki/Levelling) means finding out heights. This is another meaning, because nobody gains a level.

## Linguistics

In linguistics, [paradigm leveling](https://en.wikipedia.org/wiki/Paradigm_leveling) makes the forms of a word more alike. This is another meaning, too, and it is close to making something level.

## Game

For the game World of Warcraft Classic, there is a [leveling guide for mages](https://www.icy-veins.com/wow-classic/classic-mage-leveling-guide). It uses the word as it is used here, because it is about collecting experience.

# Experience

Experience is counted in points. The example is a hero in World of Warcraft, in the version called Forever. The hero is on level 1 and has no experience yet. For the next level, [400 points are needed](https://www.icy-veins.com/wow-forever/news/level-30-in-wow-forever-youre-not-even-a-quarter-of-the-way-to-60). In the example, all of them come from defeated enemies.

# Wolf

The [enemy](/game/enemy) is a [young wolf](https://wowcensus.io/forever/npc/young-wolf). It is on level 1, like the hero, and has 42 points of [health](/game/health).

## Prize

```rust
45.0 + 5.0 * level
```

The prize is the experience that one defeated wolf brings. On level 1, it is 50 points. The line holds for a hero who [fights alone against an enemy of the same level](https://peonbot.com/guides/kill-xp-formula).

## No bonus

The prize contains no bonus, not even the rested bonus, which is extra experience for a rested hero. Experience from anything else is not counted either. So the hero gets the 50 points only by defeating the wolf.

# Cast

The hero is a mage, who fights with [spells](/game/spell). A [cast](/game/cast) is a single use of a spell. Here the spell is [Fireball of rank one](https://zephras.com/forever/enUS/spell/133), its first version, and each cast takes 1.5 seconds.

## Two Fireballs

```rust
life / 2.0
```

The example is calculated with a model, which is simpler than the game. In it, two equal hits defeat the wolf. `life` is the wolf's 42 points of health, so each hit does 21 points of [damage](/game/damage). This is the minimum. With weaker hits, the fight would take longer.

## Simplification

The model has no pushback, so a hit on the mage does not delay a cast. The impact is instant, so a Fireball hits at the moment when its cast ends. This means that only the casts decide how long the fight lasts.

# Fight

```rust
cast + cast
```

This line gives the duration of one fight. `cast` is the 1.5 seconds of one Fireball, so the fight lasts 3.0 seconds.

## Series

A single fight is not yet leveling. The hero fights one enemy after another, and the experience adds up. The series begins with the first move and ends with the last defeat of an enemy.

## Leftover

Something is left over from each fight for the next one. This includes the experience and the equipment. It also includes the loot, which is what the hero takes from the enemy, and the [purse](/game/purse) with the coins.

Health and mana, the power that spells use up, are left over, too, but only as much as the fight has not taken.

# Duel

A duel is a fight between two opponents, and it serves here as a comparison. In its model, everything is reset, so nothing is left over for another fight. In leveling there is no such reset. What the mage has lost in the fight has to come back in another way.

# Rest

It comes back in a [rest](/game/rest), a pause between two fights.

## Mana

For the mana, the mage [drinks](/game/rest/drink) [Refreshing Spring Water](https://zephras.com/forever/enUS/item/159). A full drink takes 18 seconds.

## Health

```rust
loss / recovery
```

This line says how many seconds the health needs. `loss` is the health that the fight has cost, and `recovery` is the health that comes back per second. The rate is steady, so it is the same in every second. The mage takes the recovered health into the next fight.

## Overlap

Health and mana come back at the same time, so only the longer wait counts. In the model, the health is back before the drink is over, so the drink is the longer wait.

The mage carries the water along and takes a full drink in each gap between two fights. So every rest lasts 18 seconds. After that, the mage still has to get to the next wolf.

# Road

```rust
distance / speed
```

The road leads from one opponent to the next, and the line gives the travel time in seconds. In the model, `distance` is 35 yards, which is the range of Fireball. `speed` is 7 yards per second, the speed of a [run](https://warcraft.wiki.gg/wiki/Movement). So the travel takes 5 seconds.

## After the drink

The mage sets out only after the drink. So the rest and the travel do not overlap, and their times are added.

# Level time

```rust
count * duration + (count - 1.0) * (rest + travel)
```

The level time is how many seconds the whole series takes. `duration` is the 3 seconds of a fight, `rest` is 18 seconds and `travel` is 5. Only the number of wolves, `count`, is still missing.

## Count

```rust
(needed / prize).ceil()
```

`needed` is the 400 points for the next level, and `prize` is the 50 points for one wolf. So the mage has to defeat 8 wolves. `ceil` rounds up, because only whole opponents count. The line requires inputs above zero.

## Surplus

If the last wolf brings more points than are needed, the surplus counts towards the level after that. Here 8 wolves bring exactly 400 points, so there is no surplus.

## Gaps

```rust
count - 1.0
```

After the last fight, the level is reached, and the series needs no more rest and no more travel. So there are only 7 gaps between the 8 fights.

## Result

The 8 fights take 24 seconds. Each gap takes 23 seconds, so the 7 gaps take 161. Together that makes 185 seconds, a little more than three minutes.

## Prediction

The result is a [prediction](/agents/prediction) of the time from the first cast to the last defeat. It is an estimate for normal opponents, without a bonus and without any other waits. Every fight, every rest and every travel takes the same time in it. If the times differ, they are added one by one.

The estimate does not say whether another opponent would be the better choice.

# Next opponent

```rust
time + chance * defeat
```

An opponent who is quickly defeated can still be a risk. The line gives the expected time of a single attempt. `time` is how many seconds a success takes. `chance` is the probability that the hero is defeated, and `defeat` is how many extra seconds this costs. If the chance is zero, only the time remains.

## Repeated attempts

The line does not cover a second attempt after a defeat. Repeated attempts are calculated separately.

## Quest

A [quest](/game/quest) is a task for a reward. It can matter for the choice of the opponent, because it brings experience and a reward. The level time above does not include it.

## Policy

A [policy](/agents/policy) is a rule that says in advance what to do. Here it takes the least expected time, and this means the time for the whole route and not only for the next fight. A comparison is fair only if all the routes have the same goal, the next level.

# New level

When the hero reaches this goal, a visit to the trainer can be useful. The trainer teaches heroes, and a new level can make a new lesson possible.
