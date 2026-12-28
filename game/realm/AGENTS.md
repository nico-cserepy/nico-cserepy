A realm is one copy of the world of a [game](/game), kept running by a program that applies the rules.

# Dictionary

In the dictionary, a realm can be [a kingdom, a field or a world](https://en.wiktionary.org/wiki/realm). Here it is a world, and more exactly one copy of the world of a game.

## Near synonym

*Server* is a near synonym of the word. The server is the program, and the realm is the copy of the world that this program keeps running.

## Other sense

A realm can also be [a sphere or domain](https://www.merriam-webster.com/dictionary/realm), as in “the realm of music”. This sense is not meant here.

# Etymology

*Realm* goes back to the Old French [*reaume*](https://en.wiktionary.org/wiki/realm#Etymology), which meant *kingdom*.

# Usage

Other people use the word as well, and not all of them mean a game.

## Government

In government, a [Commonwealth realm](https://en.wikipedia.org/wiki/Commonwealth_realm) is a country that has the same monarch as the other Commonwealth realms. This is another meaning, because a country is not a copy of a world.

## Geography

In geography, a [biogeographic realm](https://en.wikipedia.org/wiki/Biogeographic_realm) is a very large area of land that is set apart by the species living there. This is another meaning, too, because nobody is playing.

## Games

In [World of Warcraft](https://en.wikipedia.org/wiki/World_of_Warcraft), a realm is a copy of the game's world. This is the meaning here.

# World

In the example, a [hero](/game/hero) follows a route through the world and meets [enemies](/game/enemy) on the way. The game can have several copies of this world, and the hero is in one of them.

## Server

The server applies the rules. It decides what happens in the realm when the hero does something.

## Database

The database is where the characters are saved. The hero is one of them.

## Client

The client is the program that the player sees. It shows a view of the world, but the rules are applied by the server.

# Version

The version is the state of the game that the realm uses. It includes the rules of the server and the game tables, which hold the values that the rules work with. It also includes every hotfix, a small correction that is made quickly.

## Before the trial

A trial is play that measures something, here how well the hero does on the route. An update changes the version, so it is made before the trial.

## Within the trial

Within a trial, the version is fixed. Otherwise the hero would play the first part of the route in one version and the rest in another.

# Clock

A realm has two kinds of time. Wall time is what a clock on the wall shows. Game time is the time that passes in the world of the game.

## Load

The load is how much work the server has to do. If it is too high, there is a slowdown: game time passes more slowly than wall time.

## Observation

An observation is a look at the state of the world. The interval is the time from one observation to the next, and it is counted in game seconds.

## Decision

A decision settles what the hero does next. It takes a moment, and this delay is counted in game seconds, too. So a slowdown does not change what the two numbers mean.

# Ground

The ground is the part of the world where a hero plays. When two heroes play at the same time, it matters whether they share it.

## Shared

On shared ground there is competition. For example, both heroes may want to fight the same enemy, and only one of them gets it.

## Separate copies

If each hero has a separate copy of the ground, there is no contact between them. Neither can take anything away from the other.

## Same server

Two separate copies can still be on the same server. Then they share its load, so a slowdown can affect both heroes, although they never meet.

# Comparison

A [policy](/agents/policy) is a rule that says in advance what to do. To find out which of two policies is better for the hero, somebody compares two trials, one with each policy.

## Policy

The policy is the one change between the two trials. Everything else stays the same, because otherwise nobody could say where a difference comes from.

## Same start

Both trials begin with the same hero and the same enemies, each in the same condition.

## Same route

The hero follows the same route in both trials. A shorter route would save time even with the worse policy.

## Same ground

The ground is the same in both trials, and so is the competition on it. A hero who has the ground alone is not compared with one who has to share it.

## Same clock

Both trials have the same observation interval. A hero who sees the world more often can react sooner, and this would not be due to the policy.

## Same version

Both trials have the same server rules, the same game tables and the same hotfixes.

# Record

The record of a trial holds what was expected and what happened.

## Prediction

The [prediction](/agents/prediction) is written down before play begins. It says what outcome somebody expects.

## Outcome

The outcome has two parts. One is how much game time the hero needed for the route. The other is how many defeats the hero suffered.

## Unfinished

A trial is unfinished if it stops before the end of the route. Its game time is then a lower bound: the whole route would have taken at least that long. The record says so, because the number would otherwise look like a finished time.

## Repeat

A repeat is the same trial once more, with the same policy. The outcome can still be different, and this difference is the variation. If two policies differ by no more than that, the difference may be chance.
