A refresh is a new question to a source, with which an [agent](/agents) wants to find out whether its copy is still current.

# Dictionary

In the dictionary, a refresh can be the [reload of a web page](https://en.wiktionary.org/wiki/refresh), which shows what has changed. This is the sense chosen here. To refresh something can also mean to [renew it](https://en.wiktionary.org/wiki/refresh) or to [update the memory of a computer](https://www.merriam-webster.com/dictionary/refresh). These two senses are not meant.

The word with the nearest sense is *polling*. Polling follows the clock, while a refresh can also be a single question.

# Etymology

*Refresh* goes back to the Old French [*refrescher*](https://en.wiktionary.org/wiki/refresh), which contains the word for *fresh*.

# Usage

Other people use the word as well, and not always in the sense chosen here.

## Memory

One kind of computer memory loses its content after a short time. So the content is read again and again and [written back unchanged](https://en.wikipedia.org/wiki/Memory_refresh). This is another sense, because nobody asks whether something has changed.

## Cache

A cache is a store of copies. The standard for caches on the web describes [validation](https://www.rfc-editor.org/rfc/rfc9111.html), in which the cache asks the source whether a stored copy may still be used. This is close to the sense chosen here.

## Access token

An access token is a kind of key that lets a program use a service. When it expires, the program can get a new one with a [refresh token](https://www.rfc-editor.org/rfc/rfc6749.html). This is another sense, because a permission is renewed and not a copy.

# Request

The example is an agent that has a copy of a [page](/web/page). Its [principal](/agents/principal) asks what the page says now. This is a request for the current copy, so the agent refreshes the copy before it answers.

## No request

If there is no request, the agent fetches nothing.

## Each source

An answer can depend on several sources. Then the agent refreshes each of them, because a single old copy can make the whole answer wrong.

## Linked page

The page can contain [links](/web/link) to other pages. A link alone is no reason to fetch the page behind it.

# Source

The source is the place that the copy comes from, in the example the page. What happens to the copy depends on what the source answers.

## Fresh

A copy is fresh until its expiry. This is the time up to which it counts as current.

## Unchanged

If the page is unchanged, the agent keeps its copy. It only records the time of this verification.

## Changed

If the page has changed, the agent fetches a new copy.

## No answer

If the source does not answer, the copy is stale, which means that nobody knows whether it is still current. It keeps its original time, because the failed attempt has verified nothing.

## No copy

If the agent has no copy and gets no answer either, it reports that the source is unavailable.

## Old snapshot

A snapshot is a copy that records one earlier state of the page. An old snapshot gets no update, because it would then no longer show this state. Its [hash](/git/hash), a number calculated from the content, shows whether it is still the same.

## Reload

A browser can answer a reload with a saved copy. Then the source has not been asked, so this reload is no refresh.

# Catalog

A catalog is a list that describes items, such as pages, and says where to find them. DCAT is a standard for catalogs of data. In it, the [description has a date of its own](https://www.w3.org/TR/vocab-dcat-3), apart from the date of the item.

## Date

The date of the description belongs to the entry in the catalog. The date of the last verification says when somebody last looked at the item itself. A new date of the first kind does not replace one of the second.

## Missing item

An entry can be unchanged although its item is missing. So the agent verifies the item first and does not rely on the entry alone.

# Calculation

An agent can calculate a result from the numbers of several sources. These numbers can differ in age, so the agent gives the age of each one with the result.

## Copied number

A page can contain a number that was copied from somewhere else. A refresh of this page does not show whether the number is still right at its origin. So the agent verifies it there first.

## Stale number

If a number is stale, the result comes with a warning that gives its age.

# Clock

```rust
standing_request && !notification
```

A refresh can also follow the clock and take place at regular intervals. This [statement](/language/statement) says when that is allowed. The sign `&&` means “and”, and `!` means “not”. So the principal must have made a standing request, and the source must offer no notification.

## Standing request

A standing request holds for more than one refresh. It is valid until the principal withdraws it.

## Notification

A notification is a message in which the source itself reports a change. It is the first choice, because the agent then does not have to ask again and again.

## Polling

If there is no notification, the agent asks the source at regular intervals. This is polling.

## Missed change

Polling can miss a change. If the page changes and changes back between two questions, the agent sees the same page both times.

## Installation

Polling may need a program that starts by itself. Its installation is an [effect](/agents/effect), a step that needs the principal's yes. The standing request does not include this yes, so the installation needs a separate approval.

# Command

```rust
!(repeats || timers)
```

A command is a line of text with which an agent starts a program. The sign `||` means “or”. So the answer is yes if the command neither repeats a question nor sets a timer. If the answer is no, a warning follows.

## Timers

`timers` is true for a command that makes something start by the clock. With `crontab` this follows a schedule, and with `launchd` it can follow an interval.

## Repeats

```rust
remote && same && (sleep || watch) && !retry
```

`repeats` is true if a command asks another computer the same question again and again. `remote` means that it reaches another computer, for example with `curl`, `ssh` or the `git fetch` of [Git](/git). `same` means that the question stays the same.

`sleep` is a pause between two questions. `watch` is a program that runs a command again at regular intervals. One of the two is enough.

## Loop

A loop runs a part of a command several times. `for` goes through a list, `while` goes on as long as something is true, and `until` goes on until something becomes true. With a pause inside, a loop can wait for a changed answer. If it asks another computer, this is polling, too.

## Retry

A retry is a new attempt after the connection has failed. The source has not answered yet, so the retry does not count as a repeated question.

# Warning

The warning tells the agent that a command looks like polling. It does not block the command, so the agent itself has to do what is right.

## No request

If there is no standing request, the agent stops.

## Standing request

If there is a standing request, the agent continues. In its next reply, it names the standing request.

## Allowed

Three things are allowed and need no warning. A loop may ask a varying question, for example fetch a different page each time. A command may wait for something on its own computer. And `crontab` may be used to list the schedule, as long as it changes nothing.

## Blind spot

The warning sees only the command itself. If the loop is in a script file, the command shows just the name of the file. An unknown program can also ask again and again without being noticed. In both cases the agent has to notice the polling without a warning.
