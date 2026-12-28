A triple is a row of three [names](/language/name) in which the first and the third stand for things, and the second says how the first is related to the third.

# Etymology

*Triple* goes back to a Latin word that means [*threefold*](https://en.wiktionary.org/wiki/triple#Etymology). So the word gives the number, but it does not say what there are three of.

# Dictionary

In the dictionary, a triple can be a [hit in baseball](https://dictionary.cambridge.org/dictionary/english/triple). This sense is not meant. It can also be an [ordered group of three](https://en.wiktionary.org/wiki/triple#Noun). This is the sense chosen here, with one addition: the name in the middle stands for a relation.

The word with the nearest sense is *trio*. A trio is a [group of three](https://en.wiktionary.org/wiki/trio#Noun), too, but the word says nothing about an order.

# Usage

Other people use the word for ordered groups as well, but the middle is not always a relation.

## Mathematics

In mathematics, a Pythagorean triple consists of three whole numbers that can be the sides of a [triangle with a right angle](https://en.wikipedia.org/wiki/Pythagorean_triple). This is another meaning, because none of the three numbers says how the other two are related.

## Web

RDF is a standard for data on the web. A triple there states a [relation between two things](https://www.w3.org/TR/rdf11-concepts). This is the meaning here.

## Database

SPARQL is a language for questions to a database with such data. A [question](https://www.w3.org/TR/sparql11-query) there is built from triples, too, and a place in them may be left open. This is the same meaning, and in both cases each of the three places has its own task.

# Places

The example is an [agent](/agents) that acts for its [principal](/agents/principal), who decides what is to be done. As a triple, this is `agent acts-for principal`.

## Subject

The first place is the subject. It is the thing that the triple says something about, here the agent.

## Predicate

The second place is the predicate. It names the relation, here `acts-for`.

## Object

The third place is the object. It is the thing to which the relation leads, here the principal.

## Direction

The order of the places gives the relation a direction. `principal acts-for agent` consists of the same three names, but it says something else: now the principal would be the one who acts for the other.

## Graph

A [graph](/mathematics/graph) is a set of points together with the ties between them. A triple is one such tie. The subject and the object are its two points, and the predicate says what kind of tie it is.

The agent also makes a [proposal](/agents/proposal), which the principal can accept or refuse. This is a second triple, `agent makes proposal`. Both begin at the same point, so they hang together in the graph.

# Table

The same ties can also stand in a table:

| | acts-for | makes |
|---|---|---|
| agent | principal | proposal |
| principal | | |
| proposal | | |

## Row and column

Each thing has a row, and each relation has a column. The row stands for the subject and the column for the predicate. The object is in the cell where the two meet.

## Sparse cells

Most relations fit only a few things, so most of the cells stay empty. Here it is four of six. Each further relation adds a whole column, even if only one cell in it is filled.

With triples, an empty cell takes up no space, because nothing is written down for it. But there is also no fixed cell in which one could look something up.

# Question

A question to the triples has the form of a triple itself. A place that is not known remains a gap, written here as `?`.

## Gap

Each place can be the gap:

- `? acts-for principal` asks who acts for the principal.
- `agent ? principal` asks how the agent is related to the principal.
- `agent acts-for ?` asks for whom the agent acts.

## No gap

A question without a gap asks about existence. `agent acts-for principal` is then the question whether there is this triple, and the answer is yes or no.

## Many answers

A question with a gap can have many answers. If several agents act for the same principal, each of them is an answer to the first question. More than one place can be open, too: `agent ? ?` asks for everything that is said about the agent, and both triples of the example answer it.

# Match

```rust
question.iter().zip(triple).all(|(asked, given)| asked.is_none_or(|asked| asked == given))
```

A triple is an answer if it matches the question. This [statement](/language/statement) says whether it does.

## Array

`triple` is an array, a row with a fixed number of values. Here the values are three strings, which are pieces of text: `["agent", "acts-for", "principal"]`.

## Option

`question` is an array of three places as well, but each of them is an `Option`, a value that may be missing. A gap is `None`, and a known name is, for example, `Some("agent")`. The function `is_none_or` says yes [if the value is missing or passes the test](https://doc.rust-lang.org/std/option/enum.Option.html#method.is_none_or). So a gap matches every name.

## Pairs

`zip` puts each place of the question together with the same place of the triple. In each pair, `asked` comes from the question and `given` from the triple. `all` allows no exception, so all three pairs have to fit.

For `? acts-for principal`, the triple `agent acts-for principal` gets a yes. `agent makes proposal` gets a no, because `makes` is not `acts-for`. The line judges a single triple, so for all the answers it has to be repeated with every triple there is.

# Index

An index is an order of the triples in which the answers stand side by side. Then most of the triples need not be looked at.

## Sort

The triples can be sorted by subject, then by predicate and then by object. Everything about the agent then stands together, and within it everything with `acts-for`. This helps with `agent ? ?` and with `agent acts-for ?`, because the known places come first.

## Other gap

In `? acts-for principal`, the gap comes first. The agents that act for the principal may be scattered over the whole order, so only a search through all the triples finds them.

## Rotation

A rotation moves the first place to the end. The same triples are then sorted a second time by predicate, object and subject, and a third time by object, subject and predicate. For every question with at least one known place, one of the three orders has the known places at the front.

## Git

[Git](/git) is a program that records the versions of a folder. A triple can be a path there: `agent/acts-for/principal`. The prefix, which is the beginning of the path, then serves as the index. `agent/acts-for/` leads to everybody for whom the agent acts.

A gap at the front leaves no prefix, so a path helps here only if it is stored in another rotation, too. In every rotation, however, the path has only three parts.

# Fourth

Sometimes there is something fourth to say, such as who has stated the triple. None of the three places is meant for this.

## Author and time

If the triple is a path in Git, the [commit](/git/commit) can hold the fourth. A commit is one recorded version of the whole folder, and it names an author and a time. The triple itself stays as it is.

## Parent

The parent is the commit directly before. If a triple is in the commit but not in its parent, it was added with this commit. So the author and the time belong to the recording of the triple. They do not say when the agent made the proposal.

## Event

The making of the proposal is an event. [Reification](/language/reification) turns such an event into a thing with a name of its own, and this name can be the subject of further triples. One leads to the agent, one to the proposal and one to the time.

Each of them has three places again. Whatever else is to be said about the event gets one more triple.
