A domain is a field in which one [principal](/agents/principal) has the last word.

# Etymology

*Domain* goes back to a Latin word for an [owner](https://en.wiktionary.org/wiki/domain). So at the beginning of the word stands somebody to whom something belongs.

# Dictionary

In the dictionary, a domain can be a [field](https://en.wiktionary.org/wiki/domain), for example a field of knowledge. It can also be an area under somebody's [authority](https://www.merriam-webster.com/dictionary/domain). Both senses are meant here: there is a field, and somebody decides in it. A domain can also be [land](https://www.merriam-webster.com/dictionary/domain) that belongs to somebody. This sense is not meant.

## Nearest sense

The word with the nearest sense is [*scope*](/language/scope). In the dictionary, a scope is the [extent](https://www.merriam-webster.com/dictionary/scope) of something, so it says how far something reaches. A domain also has somebody who decides there.

# Usage

Other people use the word for a field as well, but not always for one with a principal.

## DNS

DNS is the system of names on the internet. Its names form a [tree](https://www.rfc-editor.org/rfc/rfc1034.html), and a domain is one name in this tree together with everything below it. This is close to the sense chosen here.

## App

On Apple's systems, an [app](/computer/app) has an [identifier](https://developer.apple.com/library/archive/documentation/General/Reference/InfoPlistKeyReference/Articles/CoreFoundationKeys.html), a name by which the system recognizes it. It is written like the name of a domain, but in reverse order.

## Software

For people who build software, the domain is the field for which a program is made. In a large field, different groups can have a different [vocabulary](https://martinfowler.com/bliki/BoundedContext.html), so the same word does not mean the same to all of them.

## Mathematics

In mathematics, a domain belongs to a function. It consists of all the [inputs](https://en.wikipedia.org/wiki/Domain_of_a_function) that the function accepts.

# Function

A function is a rule that gives an answer to an input. The same input always gets the same answer.

## Division

A division by zero has no answer. So if a function divides by its input, zero does not belong to its domain.

## Check

Whoever uses such a function checks the input first. The check shows whether the input lies in the domain.

## Other sense

This is another sense of the word and not the one chosen here. The border of such a domain follows from the function, and no principal has drawn it.

# Border

In the sense chosen here, the border shows how far the word of the principal counts. Inside it, the principal has the last word. If others disagree about something there, the principal's decision holds.

## Delegated scope

The principal can let an [agent](/agents) act in a delegated scope. This is a limited part of the domain, and the last word remains with the principal.

## Outside

Outside the border, the principal has no authority. What they have decided for their own domain does not hold there. This is also true of a decision about the meaning of a word.

# Language

A familiar word can have a different meaning in a domain. In a chat, a [thread](/agents/thread) is a series of messages and not something for sewing. In [Git](/git), a program that records versions, a branch is a line of work and not a part of a tree.

## Dictionary

The dictionary of a domain says what its words mean there. An agent reads it before the work, so that it understands the task. It looks there again before the reply, so that it uses the words in the same sense.

## Choice of words

Where an ordinary word is enough, the agent uses the ordinary word. It uses a term of the domain only where the term is necessary.

## Changed meaning

If a word is to get a changed meaning, this needs a [proposal](/agents/proposal). The principal of the domain decides about it.

## Delegated source

The dictionary can also leave the meaning of a word to another source. If the target of such a reference is missing, the agent stops and does not guess the meaning. To look for the target at all, it needs an address.

# Address

The example is a [page](/web/page) that contains the dictionary of a domain. Its address is `https://docs.example.com/dictionary`.

## Protocol

At the beginning stands `https`. This is the [protocol](/web/protocol), the set of rules for the messages with which the page is fetched.

## Subdomain

After it comes `docs.example.com`. The domain is `example.com`, and with `docs` in front of it, the name stands for a subdomain. This is a domain inside another one.

## Path

The rest, `/dictionary`, is the path. It says which page is meant.

## Change

A change to the page needs permission, because the principal of the domain has the last word there. The address can remain the same when the text changes.

## Fixed text

So the address alone does not say which version of the text is meant. For a fixed text, a [hash](/git/hash) is needed, a number that is calculated from the content.

## Expiry

The registration of a domain on the web has an expiry. After that, the domain can get a [new owner](https://www.icann.org/resources/pages/expired-2013-05-03-en), and the same address then belongs to somebody else.

# Delegation

A principal can also hand over a part of a domain on purpose and keep the rest. This is a delegation.

## Subdomain

The subdomain `docs.example.com` can have another principal than `example.com`. This principal then has the last word in the subdomain.

## Zone

In DNS, the part that has been handed over is a [zone](https://www.rfc-editor.org/rfc/rfc9499.html) of its own. A zone is a part of the tree that is managed separately.

## Withdrawal

The delegation can be withdrawn. Then the last word goes back to the principal of the parent, which is the domain above. In the name of the subdomain, the parent stands at the end.

# Order

```rust
name.rsplit('.').collect::<Vec<_>>().join(".")
```

This line puts the parent first. The labels are the parts of the name between the dots. The line takes them one by one from the end and joins them with dots again. So `docs.example.com` becomes `com.example.docs`.

## Repetition

If the line is applied to its own result, the original name comes back. So nothing is lost in the new order.

## Sorted list

In a sorted list, the reversed names of all the subdomains of `example.com` begin in the same way. This makes them neighbours. In the usual order, they would be sorted by their first label and could stand far apart.

# Signature

Reversed names also occur in a list of apps. There an app can stand under its bundle identifier, for example `com.example.docs`. A bundle is the folder that holds the app.

## No proof

The identifier contains the name of a domain, but this is no proof. It does not show that the app comes from the principal of `example.com`.

## Signer

The signature of the app says more, because it leads to the signer. Whether the app deserves [trust](https://developer.apple.com/library/archive/technotes/tn2206/_index.html) depends on who has signed it.
