A concordance is a list that gives, for each meaning of a word in this dictionary, all the places among the folders where the word is used with this meaning.

# Etymology

*Concordance* goes back to a [Latin word for agreement](https://en.wiktionary.org/wiki/concordance#Etymology). It belongs to the verb *concordo*, which means [*to agree*](https://en.wiktionary.org/wiki/concordo#Latin).

# Dictionary

In the dictionary, a concordance can still be an [agreement](https://dictionary.cambridge.org/dictionary/english/concordance), and this is not meant. It can also be a [list of words](https://en.wiktionary.org/wiki/concordance#Noun) that shows where each of them occurs. This is the sense chosen here.

The word with the nearest sense is *index*. An index leads to the [pages](https://en.wiktionary.org/wiki/index#Noun) of a book on which something is found. A concordance here leads to places among folders.

# Usage

Other people also make such lists, but they look for the words in running text.

## Scripture

A concordance of the Bible leads from a word to the [passages](https://en.wikipedia.org/wiki/Bible_concordance) in which it occurs.

## Language

For people who study a language or the work of an author, a concordance shows each word with its [context](https://en.wikipedia.org/wiki/Concordance_(publishing)), the words around it.

## Programs

NLTK is a collection of programs for working with language. Its concordance shows every occurrence of a word, again [with some context](https://www.nltk.org/book/ch01.html).

In all three cases, somebody wants to see how a word is used. Here, this is an agent.

# Agent

An [agent](/agents) acts for its [principal](/agents/principal). The example is the word *interrupt*. In a [game](/game), an [interrupt](/game/interrupt) is an action with which a [hero](/game/hero) stops the [spell](/game/spell) of an [enemy](/game/enemy). The agent wants to propose a change to this meaning.

## Meaning

If the meaning changes, it changes wherever the word is used with it. This also affects places that nobody has touched.

## Proposal

The agent therefore names every use in its [proposal](/agents/proposal), to which the principal says yes or no. So the principal sees beforehand what a yes would affect.

## Nexus

The related uses of a word form its nexus. The agent looks at them together, and not only at the one that it happened to meet. To find them all, it has to know what counts as a use.

# Path

A path leads from folder to folder, and each folder on it has a [name](/language/name).

## Occurrence

An occurrence is a place where a folder has the word as its name. In `game/position/pillar/interrupt`, the last folder is an occurrence of *interrupt*. It lies in the folder of another word, [position](/game/position).

## End

The end of a path is a file and no longer a folder, but its name is a use, too. The path `game/enemy/arena/reversal/hero` ends with a use of *hero*.

## Descendants

The descendants of a folder are all the names inside it. In `game/position/pillar/interrupt`, two of them are `cooldown` and `substitute`. So more than one path leads through this folder, but the use is not counted again for each of them.

## Equal hash

A [hash](/git/hash) is a number calculated from a content. Two folders with the same content have an equal hash. If they lie at distinct paths, they are still two uses.

## Exclusions

Three things are not counted:

- **Own definition:** The folder `game/interrupt` defines the word, so it is not a use of it.
- **Prose:** The sentences of the texts do not count, but only the names.
- **Source address:** The address `en.wiktionary.org/wiki/interrupt` can stand among the names, but its last part belongs to the address of a page.

What remains are all the uses of the word, but not yet what it means in each of them.

# Sense

The sense is the meaning that a word has at one place.

## Spelling

The same spelling can have another meaning. In `agents/scope/two-meanings/computer/interrupt`, the word stands for something in a computer, and no hero stops a spell there.

## Scope

The [scope](/language/scope) is the area in which a word has one meaning. It leads from each use to the nearest [definition](/language/definition) that fits. For the interrupt in the folder of the position, this is `game/interrupt`. The interrupt in the computer does not fit there, so it is not listed under this meaning.

## Tie

In a tie, two definitions are equally near and fit equally well. The concordance cannot decide this, so it is left to a [reader](/language/reader).

Once every use has its sense, the agent knows where the new meaning would arrive. From there, it can go further.

# Trace

To trace a word means to follow its uses from one word to the next.

## Other definitions

A use of *interrupt* can help to define another word, such as *position*. If the interrupt changes, the position may be affected as well. So the agent looks up the uses of *position*, too, and repeats this with each word that it finds.

## Circle

Words can define each other in a circle. Then the trace comes back to a word where it has already been. The agent visits each word only once, so it comes to an end.

A trace is only right if all its steps belong to the same state of the folders.

# Tree

The tree is the whole of the folders and files at one moment.

## Dictionary

The concordance is made from the tree of this dictionary. It needs only the names in it.

## Single version

All the uses come from a single version. If some came from an older one, the list could show a use that no longer exists beside one that is new.

## Root

The root is the top folder, and it has a hash. This one number says to which version a concordance belongs.

# Cache

A cache is a stored result that need not be calculated again each time. The concordance can be kept in one.

## Outside the tree

The cache lies outside the tree. So it is not a part of the dictionary, and its content does not count as a use.

## Root change

If the hash of the root changes, the cache belongs to an old version. The concordance is then built again from the new tree.

## Check

A [check](/agents/check) compares the cache with the tree and looks for two mistakes. An omission is a use that is in the tree but not in the cache. An extra is an entry in the cache for which the tree has no use.
