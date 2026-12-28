The worth of a thing or an action in a [game](/game) is how many seconds sooner the [hero](/game/hero) reaches a goal with it than with the best alternative.

# Dictionary

In the dictionary, worth is [value](https://en.wiktionary.org/wiki/worth), and often [value in money](https://www.merriam-webster.com/dictionary/worth). Here it is a saving of time, and it is counted in seconds.

## Price

*Price* is a neighbor of the word. A price is counted in coins and says what the hero gives for a thing. The worth says how much time the hero gains by it.

# Etymology

*Worth* goes back to an [Old English word](https://en.wiktionary.org/wiki/worth) that meant *value*.

# Usage

Other people use the word as well, and they do not count it in seconds.

## Psychology

In psychology, [self-worth](https://dictionary.apa.org/self-worth) is the value that a person sees in themselves. This is another meaning, because it is not about time.

## Finance

In finance, [net worth](https://en.wikipedia.org/wiki/Net_worth) is the assets of a person or a company minus the debts. Assets are what somebody owns. This is another meaning, because the result is an amount of money.

## Engineering

In engineering, the [present worth](https://eng.libretexts.org/Courses/Johnson_County_Community_College/Engineering_Orientation/12%3A_Engineering_Economics/12.04%3A_New_Page) of future payments is the value that they have today. This is another meaning, too, because it is also an amount of money.

# Finish

```rust
without - with
```

The example is a horse that the hero can ride, and this line gives its worth. `without` is how many seconds the hero needs to the goal without the horse, and `with` is how many it takes with the horse. If the result is above zero, the horse saves time. If it is below zero, the horse costs time.

## With

On a road, `with` includes one summon. This is the spell that makes the horse appear.

## Without

`without` is the time with the best alternative, which is the fastest way to the goal without the horse. A slower way would make the horse look better than it is.

## Trial on a road

A trial measures both times. On a road, the finish is the end of the road. Both times the hero starts outdoors and on foot, and already knows how to summon the horse. So this trial comes after the riding lesson. It shows only what the summon is worth, and not what the lesson is worth.

## Trial in leveling

In [leveling](/game/leveling), the hero fights one [enemy](/game/enemy) after another to reach a higher level. Here a trial can show what a purchase is worth. Both ways have the same start and the same goal. Each is the fastest that the hero can afford, one with the purchase and the other with the alternative.

# Horse

The horse comes from World of Warcraft, in the version called Forever. It is the [Brown Horse](https://zephras.com/forever/enUS/spell/458), and its rider is a human. The hero can ride it from level 40.

## Lesson

Before the first ride, the hero takes a riding lesson, which is called Apprentice Riding. It costs 100 gold, and [the first horse is included](https://www.method.gg/wow-forever/how-to-get-a-mount-in-wow-forever-cost-requirement-and-mount-options).

## Summon

The summon is a [cast](/game/cast) of 3.0 seconds. After it, the hero is 60 percent faster than on foot. So the horse first costs time and then saves some.

# Road

A road shows when the summon is worth it. The road here is 35 yards long. This is the [range of Fireball](https://zephras.com/forever/enUS/spell/133), the greatest distance at which this [spell](/game/spell) can hit. On foot, the hero [runs 7 yards per second](https://warcraft.wiki.gg/wiki/Movement).

## On foot

```rust
distance / speed
```

This line gives `without` for the road. `distance` is the 35 yards and `speed` is the 7 yards per second, so the hero needs 5 seconds.

## On the horse

```rust
cast + distance / (speed * (1.0 + percent / 100.0))
```

This line gives `with`. `cast` is the 3.0 seconds of the summon, and `percent` is the 60 by which the horse is faster. The ride takes 3.125 seconds. Together with the summon, that makes 6.125 seconds.

## Short leg

A leg is a part of a longer way. On a leg of 35 yards, the worth of the summon is 5 minus 6.125, which is minus 1.125 seconds. It is negative, so the hero arrives sooner on foot.

## Double distance

```rust
distance * 2.0
```

On a road of 70 yards, the hero needs 10 seconds on foot. The ride takes 6.25 seconds, but there is still only one cast. That makes 9.25 seconds with the horse, so the summon is worth 0.75 seconds.

## Turning point

```rust
cast * speed * (1.0 + percent / 100.0) / (percent / 100.0)
```

This line says at which distance both ways take equally long. Here it is 56 yards, and either way takes 8 seconds. On a shorter road the worth is below zero, and on a longer one it is above zero.

# Choice

The hero can spend each coin only once. So whoever buys one thing decides against another.

## Purse

What the hero pays is missing from the [purse](/game/purse) for the alternative. The seconds that the alternative would have saved are then forgone. They are already contained in `without`, so they count only once and are not subtracted again.

## Unused coins

Coins that the hero does not use now are not lost. They can pay for something at a later level.

## Second colour

A second horse in another colour costs 20 gold and is no faster than the first. On a road it saves nothing, so its worth is zero. In leveling the worth can even be below zero, because a better purchase may have been possible with the same gold.

# Trainer

A trainer teaches the hero spells for coins. What a spell is worth depends on what the hero already has.

## New rank

A rank is a weaker or stronger version of a spell. If the hero already has the old rank, the new one is compared with it, and not with having no spell at all.

## Unused spell

A spell that the hero never uses saves no time. But its price can delay a better purchase, and then its worth is below zero.

## Last blow

A new weapon and a new spell can each make the last blow against an enemy unnecessary. If the hero has both, this blow is still saved only once. The two savings overlap, so they cannot simply be added.

## Weapon and spell

For this reason, a combined trial measures the weapon and the spell together. It shows what the two are worth as a pair.

# Quest

A [quest](/game/quest) is a task that somebody offers for a reward. It can take the hero on a detour, which costs time. In return, it brings experience, which the hero needs for the next level. The alternative is hunting, which means defeating enemies without a quest.

## Reward

The hero can wear the reward or sell it. If the hero wears it, what counts is the time that it saves later. If the hero sells it, what counts is the time that the coins save.

# Fight

An action in a [fight](/game/fight) has a worth, too. It can change how long the fight lasts and also how much time is lost afterwards.

## Button

With a button, the hero chooses an action. Its worth is measured against the best other action that is possible at that moment, and not against doing nothing.

## Cooldown

The cooldown is the wait until a spell is possible again. If the hero uses the spell late, it also comes back late. Because of this delay, the hero may be able to use it once less in the fight. The lost use is part of the calculation.

## Rest

After the fight, the hero may need a [rest](/game/rest) to get back [health](/game/health) and mana, the power that spells use up. Both come back during the same rest, so the two waits overlap and only the longer one counts. An action that shortens only the other wait saves no time here.

## Death

The [death](/game/fight/death) of the hero costs time. So an action that makes the fight shorter but more dangerous can be worth less than a slower one.

# Log

The log is the record of what was really played. For each fight, it holds the health that the hero has left at the end.

## Prediction

The [prediction](/agents/prediction) is written down before the hero sets out. It gives the arrival time for each level. Later the log shows when the hero really got there.

## Matched trials

In a single trial, the hero goes only one way, either with the thing or without it. So the log needs two trials that are matched, which means that they begin alike. Otherwise the difference could come from the start.

## Lucky drop

A drop is something that a defeated enemy leaves behind. A lucky one can make the hero faster, but this gain is not part of what the horse is worth. After such a drop, the old forecast no longer fits, and a new one is made.
