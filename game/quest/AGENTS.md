A quest is a task in a [game](/game) that somebody offers to the [hero](/game/hero) for a reward.

# Dictionary

In the dictionary, a quest can be [a search, a journey or a task](https://en.wiktionary.org/wiki/quest). The nearest sense to the one here is the [adventurous journey of a knight](https://www.merriam-webster.com/dictionary/quest). Here the word means the task, and the journey is only a part of it.

## Near-synonym

*Job* is a near-synonym of the word. For a job, somebody is hired. For a quest, nobody hires the hero, who only accepts an offer.

# Etymology

*Quest* goes back to the Latin [*quaerere*](https://en.wiktionary.org/wiki/quest#Etymology_1), which means *to search*.

# Usage

Other people use the word as well, and not always for a task.

## Laboratory

The laboratory company [Quest Diagnostics](https://en.wikipedia.org/wiki/Quest_Diagnostics) has the word in its name. Diagnostics means finding out what illness somebody has. This is another use, because here the word is only a name.

## Mythology

In mythology, the [hero's journey](https://en.wikipedia.org/wiki/Hero%27s_journey) ends with the hero's return. The quest here also has a way there and a way back. But the myth is a story, and nobody plays it.

## Games

In many video games, a [quest](https://en.wikipedia.org/wiki/Quest_(video_games)) is a task that brings a reward. This is the meaning here.

# Offer

The giver is the one who offers the quest. The offer names the task for the hero and the reward for it. The reward can be experience, which the hero needs for the next level, or coins.

# Experience

```rust
reward + kills
```

This line says how many points of experience the quest brings in all. `reward` is the points that the giver promises. `kills` is the points for each [enemy](/game/enemy) that the hero defeats on the quest, added together.

# Hunting

```rust
journey * pace
```

Hunting means defeating enemies without a quest. The line says how many points it would bring in the time that the quest takes. `journey` is the seconds for the round trip, the way there and back. `pace` is the points per second that the best hunt brings.

# Acceptance

```rust
able && worth
```

This line says whether the hero accepts the quest. `able` says whether the quest is available to the hero, and `worth` says whether it brings enough. The sign `&&` means “and”, so the hero accepts only if both are a yes.

## Worth

```rust
experience > hunting
```

A quest is worth it if it brings more points than hunting would in the same time. If both bring the same, the answer is no. This `worth` is a yes or no, while the [worth](/game/worth) of a thing, such as a horse, is a number of seconds.

## Experience only

The comparison counts only experience, as in [leveling](/game/leveling), where the goal is the next level. Coins and other rewards are left out of it.

# Equipment

```rust
saving - detour
```

The reward can also be a weapon or a spell. Then this line counts in seconds. `saving` is how many seconds the reward will save in the future, and `detour` is how many extra seconds the quest takes. If the result is above zero, the hero gains time.

## Alternative

The detour is measured against an alternative, a way without the quest that brings the same experience. The alternative can include a purchase, because the hero may be able to buy equipment instead.

## Later savings

The detour costs time now, and the savings come later. So a quest that slows the hero down at first can still be the faster way in the end.

# Route

The route is the way on which the hero does several quests. Together they can take less time than one by one.

## Shared walk

If two quests lead to the same place, the hero walks there once. So the walk counts only once and not for each quest.

## Shared kills

The same defeated enemies can count for two quests. Their points still go into the calculation only once.

## Chain

In a chain, one quest is the prerequisite of the next, so the hero has to finish it first. A chain is judged as a whole: the combined rewards of all its quests are compared with the time of the whole trip.

## Delay

If the quest takes longer than expected, the hero reconsiders it. The result can be abandonment, which means that the hero gives the quest up.
