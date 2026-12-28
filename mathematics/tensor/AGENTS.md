A tensor is a table of numbers with any number of sides, in which one [name](/language/name) from each side leads to one number.

# Etymology

*Tensor* goes back to a [Latin word](https://en.wiktionary.org/wiki/tensor) that means *to stretch*. In New Latin, the Latin of modern scholars, a tensor was a *stretcher*.

# Dictionary

In the dictionary, a tensor can be a [muscle](https://dictionary.cambridge.org/dictionary/english/tensor) that stretches a part of the body. In mathematics, it is an object that can be [represented by a table of numbers](https://en.wiktionary.org/wiki/tensor).

In computing, the table itself is called a tensor. Such a table is also called an array. This is the sense chosen here, and the other two are not meant.

# Usage

Which sense somebody means depends on the field.

## Anatomy

In anatomy, the [tensor tympani](https://en.wikipedia.org/wiki/Tensor_tympani_muscle) is a muscle in the ear that puts the eardrum under tension. This is another meaning, because it has nothing to do with numbers.

## Physics

In physics, the numbers of a tensor are coordinates. They depend on the basis, the directions that somebody has chosen for measuring. If the [directions change](https://en.wikipedia.org/wiki/Tensor), the numbers change with them by a fixed rule. This is another meaning, because a table here needs no such rule.

## TensorFlow

TensorFlow is a program library for calculating with tensors. There a tensor is an [array with any number of sides](https://www.tensorflow.org/guide/tensor). This is the meaning here.

# Table

The example is a table of the [damage](/game/damage) that [spells](/game/spell) do in a [game](/game).

## Side

A side of the table is a choice. Here there are three: the spell, the rank and the bound. The spell is Earth Shock or Frost Shock. The rank is a weaker or stronger version of the spell, here the first or the second. The bound is the low or the high end of the damage.

## Entry

An entry is one number in the table. Whoever takes one name from each side, such as Frost Shock, second and high, arrives at exactly one entry.

## Matrix

If the bound is fixed as low, only the spell and the rank are still open. What remains is a matrix, a tensor with two sides.

## List

If the spell is fixed as Earth Shock and the rank as first, only the bound is open. What remains is a list, a tensor with one side.

## Number

If all three choices are made, no side is left. So a single number is a tensor, too.

# Damage

The numbers in the example come from World of Warcraft, in the version called Forever.

## Tooltip

The tooltip is the description of a spell that the game shows. It lists a range for the damage, and the table contains only the listed values:

| spell | rank | high | low |
|---|---|---|---|
| Earth Shock | [first](https://zephras.com/forever/enUS/spell/8042) | 21.0 | 19.0 |
| Earth Shock | [second](https://zephras.com/forever/enUS/spell/8044) | 37.0 | 35.0 |
| Frost Shock | [first](https://zephras.com/forever/enUS/spell/8056) | 101.0 | 95.0 |
| Frost Shock | [second](https://zephras.com/forever/enUS/spell/8058) | 229.0 | 215.0 |

## Base range

The listed range is a base range. Extra power, which can make a spell stronger, is not counted in it.

## Hit

In a [fight](/game/fight), one can observe how much [health](/game/health) a single hit takes away. The tooltip does not give this number, and an observed hit is not an entry of the table.

## Sample

The table is only a sample, with the first and the second rank of two spells. A large table is not written out like this.

# Damage file

A large table lies in a file, and the text gives only the address of this file.

## Hash

The address contains a [hash](/git/hash), a number that is calculated from the content of the file. With it, a reader can check whether they have the right table.

## Different hash

If the hash of a file is different from the one in the address, the content is different, too. Then it is not the table that was meant.

## Equal hash

If the hashes are equal, the content is almost certainly the same. But a collision is possible, in which two different contents have the same hash. Only a comparison of all the bytes, the small numbers that make up a file, gives certainty.

# Place

```rust
(spell * ranks + rank) * bounds + bound
```

The place is a number that says where an entry stands in the [memory](/computer/memory) of a computer. This line calculates it from the three choices.

## Long row

In the example, the whole table lies in memory as one long row. The entries follow each other directly, without a gap:

| place | 0 | 1 | 2 | 3 | 4 | 5 | 6 | 7 |
|---|---|---|---|---|---|---|---|---|
| entry | 21.0 | 19.0 | 37.0 | 35.0 | 101.0 | 95.0 | 229.0 | 215.0 |

## Order

The names on each side stand in alphabetical order, and the count starts at zero. So Earth Shock is 0 and Frost Shock is 1. The first rank is 0 and the second is 1. High is 0 and low is 1.

## Frost Shock

The entry for Frost Shock, second and high is an example. `spell` is 1, `rank` is 1 and `bound` is 0. `ranks` and `bounds` say how many names these sides have, here 2 each. The result is place 6, where 229.0 stands. Once the entries can be found, they can be used in a calculation.

# Midpoint

```rust
sum(bound, damage * weight)
```

The midpoint is the number in the middle between the low and the high damage. The line goes along the side `bound`, multiplies each damage by its weight and adds up the results.

## Weight

The weight says how much an entry counts. Low and high both have the weight 0.5, so they count equally. For the second rank of Frost Shock, the halves are 114.5 and 107.5, and the midpoint is 222.0.

## Average

The average damage of many hits can be equal to the midpoint, but this is not certain. The tooltip does not give the distribution, which says how often each value in the range occurs.

## Description

The midpoint only describes the range. It is no [prediction](/agents/prediction) of how much the next hit will do.

## Matrix

The side `bound` has been added up, so it is gone from the result. The midpoints form a matrix with the sides spell and rank:

| | first | second |
|---|---|---|
| Earth Shock | 20.0 | 36.0 |
| Frost Shock | 98.0 | 222.0 |

Each of these entries is calculated only from its own two bounds.

# Graphics card

A [graphics card](/computer/graphics-card) can do the same step on many numbers at once. No midpoint needs the result of another, so the card can calculate them in parallel, which means at the same time.

## AI

Artificial intelligence, or AI, uses the same kind of calculation. There, too, numbers are multiplied by weights and added up.

# Graph

A matrix can also show how things are connected. Such a set of things and connections is called a graph.

## Arrow

A connection, also called an edge, is drawn as an arrow from one thing to another. In the matrix, the row stands for the start of the arrow and the column for its end.

## Pair

Each entry belongs to a pair of things. It is one if there is an edge from the first to the second, and zero if there is none.

## Next rank

With Earth Shock, an arrow can lead from each rank to the next one. For the first two ranks, there is a single arrow, from the first to the second:

| | first | second |
|---|---|---|
| first | 0 | 1 |
| second | 0 | 0 |
