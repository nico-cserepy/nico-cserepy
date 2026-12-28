A graph is a set of points together with the ties that join one point to another.

# Etymology

*Graph* is a clipping, which means a shortened form. The longer expression is [*graphic formula*](https://en.wiktionary.org/wiki/graph#Etymology).

# Dictionary

In the dictionary, a graph can be a [chart](https://dictionary.cambridge.org/dictionary/english/graph), a drawing that shows numbers. This sense is not meant. In mathematics, a graph consists of [vertices and edges](https://en.wiktionary.org/wiki/graph#Noun). This is the sense chosen here, and the vertices are called points and the edges ties.

The word with the nearest sense is *network*, which stands for things and their [connections](https://en.wiktionary.org/wiki/network#Noun). What the points of a graph are is left open.

# Usage

Other people use the word in the same sense, but their points are different things.

## Mathematics

Graph theory is the part of mathematics that deals with graphs. There a tie is called an [edge](https://en.wikipedia.org/wiki/Graph_theory), and it does not matter what the points stand for.

## Dictionary

A study treats whole dictionaries as graphs. The points are the [words](https://arxiv.org/abs/1411.0129), and a tie joins a word to another one that helps to define it.

## Git

[Git](/git) is a program that records the versions of a folder. A single recorded version is a [commit](/git/commit), and the commits are the points. Together with their ties they form the [history](https://git-scm.com/docs/commit-graph).

In all three cases, the ties make the points into a graph.

# Tie

A tie always belongs to two points and says that they are connected.

## Points

In a drawing, each point is a dot, and the tie is the line between two of them.

## Undirected

An undirected tie has no start and no end. The two points are neighbours, and each is the neighbour of the other.

## Direction

A tie can also have a direction. An [agent](/agents) acts for its [principal](/agents/principal), so the tie leads from the agent to the principal and not back. It is then drawn as an arrow. Where one arrow ends, another can begin.

# Net

```rust
places.iter().any(|&middle| tie(here, middle) && tie(middle, there))
```

In a net, many ties hang together. This [statement](/language/statement) asks whether two ties in a row lead from one point to another.

`places` are all the points, and `here` and `there` are the two in question. `tie` says whether a tie leads from its first point to its second. The sign `&&` means “and”, and `any` means that one fitting point is enough.

## Two steps

The path has two steps, and the point between them is the middle. The line tries every point as the middle. If both ties exist for one of them, the answer is yes.

## Commit

A commit has a tie to its parent, the commit directly before it. The parent has a tie to its own parent, the grandparent. So the line says yes for the commit and the grandparent, and the parent is the middle.

## Detour

A [link](/web/link) from one [page](/web/page) to another is a tie, too. If it is broken, there may still be a detour through a third page. To find it, one has to know for every two points whether there is a tie.

# Matrix

A matrix is a table with rows and columns, or a [tensor](/mathematics/tensor) with two sides. It can hold all the ties of a graph.

## Row

Each point has a row and a column. The row stands for the start of a tie and the column for its end.

## Zero

An entry is one if there is a tie and zero if there is none. For the three commits, the matrix looks like this:

| | commit | parent | grandparent |
|---|---|---|---|
| commit | 0 | 1 | 0 |
| parent | 0 | 0 | 1 |
| grandparent | 0 | 0 | 0 |

## Power

A power of the matrix is the matrix multiplied by itself. Its entries count the [walks](https://en.wikipedia.org/wiki/Adjacency_matrix), which are the ways along the ties. The second power counts those with two steps, and the third counts those with three.

In the second power of the example, only one entry is not zero: the one from the commit to the grandparent. It is 1, because there is one such walk. Each power counts walks of one length only.

# Reachability

```rust
reached || first && second
```

A point is reachable from another if a path leads to it, whatever the number of steps. The line says whether this is so for two points, as far as is known up to now.

`reached` means that a path between the two is already known. `first` means that a path leads from the start to a middle, and `second` that one leads from this middle to the end. The sign `||` means “or”.

## Direct ties

The calculation starts with the table of the direct ties, which is the matrix. At this stage, only paths with one step are known.

## Pair

For each pair of points, the line asks whether an intermediate point connects them. If it does, the zero becomes a one. With the parent as the middle, the commit now reaches the grandparent:

| | commit | parent | grandparent |
|---|---|---|---|
| commit | 0 | 1 | 1 |
| parent | 0 | 0 | 1 |
| grandparent | 0 | 0 | 0 |

The table of all reachable pairs is called the [transitive closure](https://en.wikipedia.org/wiki/Transitive_closure).

## Positive length

A path has at least one step. That somebody is already at a point does not make this point reachable from itself.

## Self

A point reaches itself only if a path leads away from it and back again. Such a path is a cycle. In the table, there is then a one where the row and the column of the same point meet.

## Every pair

The calculation takes one middle after another, and for each of them it goes through every pair. Three points make 9 pairs and 3 middles, so the line is calculated 27 times. For thirty points, it is already 27,000 times.

# Graphics card

A [graphics card](/computer/graphics-card) can do the same step on many numbers at once. Whether this helps depends on the rows of the table.

## Dense rows

A dense row has many ones. The graphics card works through its entries side by side, and few of them are calculated in vain.

## Processor

A sparse row consists almost entirely of zeros. It is better left to the [processor](/computer/processor), the part of the computer that carries out the instructions of its programs. The processor can follow the few ties that exist and skip the rest. An ordinary commit has such a row, because it has only one parent.

# History

The history in Git is the graph of all the commits, and each tie leads to an earlier one.

## Commit

A commit contains the [hash](/git/hash) of each of its parents, a number that is calculated from the content. These hashes are its ties.

## No cycle

The parent has to exist first, because its hash goes into the new commit. So no path leads from a commit back to itself, and the history has [no cycle](https://git-scm.com/docs/gitdatamodel).

## Merge

A merge is a commit that brings two lines of work together, so it has more than one parent. From there, two paths can lead to the same earlier commit. A graph without a cycle can therefore still have several ways to one point.

# Folder

A folder with everything that lies in it is a graph as well. The points are the folders and files, and a tie leads from each folder to what is directly in it.

## Tree

Seen by its paths, the folder is a tree. This is a graph in which exactly one path leads from the top to each point.

## Names

Git stores a folder as a list of the [names](/language/name) in it, with a hash for each entry. The list has a hash of its own. If a name changes, this hash changes, too.

## Same content

Two folders with the same content have the same hash, so Git stores them only once. Both paths then lead to one shared subtree, which is a part of the tree with everything below it. As Git stores it, the graph is no longer a tree.

## Empty file

All empty files have the same content, namely none. So they share a single blob, the form in which Git stores the content of a file. Only the names on the way there tell such paths apart.

# Word

In this dictionary, the names are words, and words can be the points of a graph, too.

## Name

A point stands for a meaning, and the name is only its label. *Graph* can mean a chart or a set of points with ties. These would be two points with the same name.

## Spelling

*Principal* and *principle* look almost the same. This makes no tie, because the spelling does not say whether one word is needed to understand the other.

## Definition

A definition makes a tie and gives it a direction. *Agent* is explained with the word *principal*, so the tie leads from *agent* to *principal*. It goes from the explained word to the one that explains it.

## Link

A link between two words has a kind, which says how they belong together. That one word explains another is one kind. That one is the opposite of another would be a different kind.

## Expression

An expression is a line that gives a word its value, such as the one under “Reachability”. It contains other words, and its value depends on them. So an expression is also a source of ties.

## Private use

A word can also be used in a private text. This use is a tie, too, but showing it to others needs permission.

## Scope

A tie holds only within a [scope](/language/scope), the area in which a word has one meaning. It also belongs to one revision, which is one version of the text. If the meaning is revised, the ties of the word have to be looked at again.

# Trace

To trace a word means to follow its ties from point to point.

## Agent

The example is an agent that makes a [proposal](/agents/proposal), a page about a word that the principal can accept or refuse. It would give the word *principal* a new meaning. Before that, the agent wants to know which other words are affected.

## Reverse path

The agent follows the ties against their direction. *Agent* is explained with *principal*, and *proposal* is explained with *agent*. So both words are dependants of *principal*, which means that their meaning depends on it. The agent checks whether their texts are still right.

## Circle

Words can explain each other in a circle, and then the trace comes back to a word that it has already passed. The agent visits each word only once, so the trace comes to an end.
