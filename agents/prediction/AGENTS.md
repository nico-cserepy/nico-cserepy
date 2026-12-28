A prediction is an expectation that an [agent](/agents) writes down before anybody knows the outcome.

# Etymology

*Prediction* goes back to the Latin [*praedictio*](https://en.wiktionary.org/wiki/prediction), which meant *foretelling*. To foretell something is to say it before it happens.

# Dictionary

In the dictionary, a prediction is a [forecast](https://en.wiktionary.org/wiki/prediction) about the future. It says [what somebody expects to happen](https://dictionary.cambridge.org/dictionary/english/prediction). This is the sense chosen here, but the first sentence of this text asks for more. An agent has to write the expectation down, and nobody may know the outcome yet.

## Nearest word

The word with the nearest sense is *guess*. A guess can stay in somebody's head, but a prediction is a written record.

# Usage

Other people use the word as well, and they do not ask for a written record.

## Statistics

In statistics, a prediction can come with an [interval](https://www.statsmodels.org/stable/generated/statsmodels.regression.linear_model.OLSResults.get_prediction.html), which is a range for the expected value. This comes close to the meaning here, because an agent can also expect a range.

## Learning

In machine learning, a prediction is the [output of a model](https://developers.google.com/machine-learning/glossary). Such a model is a program that has learned from data. This is another meaning, because the output need not be about the future.

## Processor

A [processor](/computer/processor) is the part of a computer that carries out the instructions. At a branch, a program can go on in two ways, and the processor [predicts which one](https://en.wikipedia.org/wiki/Branch_predictor) it will be. This comes close to the meaning here, because the outcome is not known yet.

# Leveling

The example is a [hero](/game/hero) in a [game](/game) who is close to the next level. In [leveling](/game/leveling), the hero defeats one [enemy](/game/enemy) after another to get experience. Two opponents are still missing, and an agent wants to say in advance how long these last [fights](/game/fight) will take.

## Open choice

The time depends on a choice that is still open: the [spell](/game/spell) with which the hero begins a fight, called the [opener](/game/spell/opener). So far, there is only a guess about it. A new [policy](/agents/policy), which is a rule that says in advance what to do, opens every fight with a fire spell.

## Several choices

If several choices are open, the agent begins with the one where it estimates its error to be the largest.

## Start and finish

The time starts with the first [cast](/game/cast), which is the use of a spell, and it ends with the second defeat. Between the fights, the hero takes a [rest](/game/rest), a pause for recovery, and walks to the second opponent. After the last fight, neither a rest nor a walk counts any more.

## Model

The agent has a model, which is a simplified picture of the game. The model begins with a state, which says how things stand at one moment, for example how much experience the hero has. From each state, it works out the next one.

# Forecast

The forecast is the time that the model expects. It is made up of three values:

- Each fight takes 4.5 seconds.
- The rest between the fights takes 18.0 seconds.
- The walk between the fights takes 10.0 seconds.

## Early

```rust
2.0 * fight + rest + walk
```

`early` is the forecast for the policy with the fire opener, made before anything has happened. `fight` is the time of one fight, and there are two of them. They take 9 seconds, and with the rest and the walk that makes 37 seconds.

## Range

The agent can also give a range. It then says in what share of the cases the time is expected to lie within the range. A single miss does not refute such a forecast, because some misses are expected.

# Log

The log is the place where the agent writes down what it expects. It does this before the [run](/computer/run), in which a computer plays through the two fights.

## Expectation

The expectation can be a quantity, and then the entry names the unit. Here it is 37 seconds. The expectation can also be a choice, for example which opponent the hero will take.

## Deadline

The deadline is the moment when anybody first knows the outcome. A result can be known privately before it is announced. Then the deadline has already passed, even if the agent has not heard of the result.

## Late entry

An entry that comes after the deadline is excluded. The same holds if the order is uncertain, so that nobody can say which came first, the entry or the knowledge.

## Version

The history of the log shows each version with its time. So a [reader](/language/reader) can check that the entry is older than the outcome.

# Clock

The clock shows how long the run really takes. The hero opens both fights with the fire spell, as the policy says.

## Simulation

The run is a simulation, which means that a computer calculates the fights. Chance comes from the seed, a number that the program is given at the start. If the program is given the same things again, the result is the same, too.

## Observed times

Each fight takes 3.0 seconds, and the walk takes 5.0 seconds. The rest is unchanged at 18.0 seconds.

## Real

```rust
2.0 * duration + rest + travel
```

`real` is the time on the clock. `duration` is the observed time of one fight, and `travel` is the observed time of the walk. The two fights take 6 seconds, and with the rest and the walk that makes 29 seconds.

## Record

The agent records every outcome, whether it agrees with the forecast or not. Here the two disagree, because 37 seconds were expected and the run took 29.

# Mistake

```rust
real - early
```

The mistake says how far the forecast was from the clock. With 29 and 37 seconds, it is minus 8 seconds.

## Sign

If the mistake is below zero, the hero has finished earlier than expected, as in the example. If it is above zero, the hero has finished later.

## Equal size

Minus 8 seconds and plus 8 seconds are mistakes of equal size. An early finish may be welcome, but the forecast was just as wrong. So the 8 seconds need an explanation.

# Luck

```rust
fair - early
```

Luck is the part of the mistake that comes from the walk, which was shorter than expected. To find it, the agent needs a second forecast, called `fair`.

## Fair

`fair` comes from the same model, but it uses the observed walk of 5.0 seconds. The fights stay at the expected 4.5 seconds each. With 9 seconds for the fights, 18 for the rest and 5 for the walk, `fair` is 32 seconds. So the luck is minus 5 seconds.

## Assumption

This calculation assumes that the walk does not depend on the policy. If the fire opener itself had made the walk shorter, the 5 seconds would not be luck.

## Estimate

Both numbers in the line are forecasts of the model. So luck is an estimated change and not a measurement. It explains only 5 of the 8 seconds.

# Fault

```rust
real - fair
```

The fault is the part of the mistake that is left when the luck has been taken away. With 29 and 32 seconds, it is minus 3 seconds. It comes from the two fights, because each of them was 1.5 seconds shorter than the model expected.

## Sum

Luck and fault together make up the mistake: minus 5 and minus 3 are minus 8.

## Residual

The fault is a residual, which means that it contains everything that is still unexplained. Chance can be a part of it, too. A spell may have done more [damage](/game/damage) than usual, which means that it took more points away from the opponent.

## Single run

For this reason, a single run is no proof. It shows neither that the model is wrong nor that the fire opener is the better choice.

# Comparison

The comparison shows which of two policies is faster. One opens every fight with a fire spell and the other with a frost spell. What counts is the total time, from the first cast to the second defeat.

## Matched starts

Both policies start under the same conditions. The opponents are the same, and so is the [health](/game/health), which says how much damage somebody can still take.

## Same seed

Even with the same start, chance remains. So the runs are made in pairs, one run with each policy, and both get the same seed. The seed is an [input](/computer/input), which is data that a program receives from outside.

## Repeated trials

The trial is repeated with many pairs, and each pair gets a different seed. At the end, the average time of one policy is compared with the average time of the other.

## Selection bias

All the runs have to count. If somebody picked out only some of them, the difference could come from this selection and not from the policies. This is called selection bias.

## Changed conditions

The result holds for the conditions of the comparison. If they change, for example because the opponents are stronger, the policies have to be compared again.

# Next run

For the next run, the agent looks for a short rule that fits many runs and not only the last one.

## Unexplained gain

Sometimes the hero is faster than expected, and nobody can say why. Such a gain is no lesson, so the agent does not make a rule out of it.

## New test

Two rules can fit the same runs. Then a new [test](/computer/test) compares what each of them expects with what happens. If both are equally accurate, the agent keeps the shorter rule.
