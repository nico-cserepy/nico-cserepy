A credential is a signed claim that a [reader](/language/reader) can check with a key.

# Etymology

*Credential* goes back to the Latin [*credentia*](https://en.wiktionary.org/wiki/credential), which means *trust*.

# Dictionary

In the dictionary, a credential is something that such trust can rest on: [evidence of a status](https://en.wiktionary.org/wiki/credential). This is the sense chosen here, but it is narrower. The evidence is a signed claim, and the reader has a key to check it.

The word with the nearest sense is *claim*. A claim only says that something is so. A credential is a claim with a signature, so there is something that the reader can check.

Credentials can also be [qualifications or the details for a login](https://dictionary.cambridge.org/dictionary/english/credential). These two senses are not meant, but other people do use the word for a login.

# Usage

## Git

[Git](/git) is a program that records versions. There, credentials are what somebody needs for a [login](https://git-scm.com/docs/gitcredentials), such as a password. This is another meaning, because a password opens something and does not claim anything.

## Browser

A [browser](/web/browser) is a program that shows websites. For it, a credential is [information about a user](https://developer.mozilla.org/en-US/docs/Web/API/Credential). This is closer to the meaning here, because it says something about somebody.

## Web

On the web, a verifiable credential comes from an [issuer](https://www.w3.org/TR/vc-data-model-2.0), who makes the claims in it. This is the sense chosen here. But an issuer alone is not enough: somebody has to show the credential, and somebody has to read it.

# Build

The example is a program that is built from the folder [`agents/check`](/agents/check). A [build](/computer/run/build) is the work that turns the lines in a text into a program. An [agent](/agents) shows the program to its [principal](/agents/principal), together with a credential that says where it comes from.

## Issuer

The issuer is whoever makes the claims. Here it is a build service, which carries out builds for others.

## Claim

A claim says [something about a subject](https://www.w3.org/TR/vc-data-model-2.0), and here the subject is the program. The first claim names the [commit](/git/commit) that it was built from, which is one recorded version of a folder. The second names the output, which is the finished program. Both are given as a [hash](/git/hash), a number calculated from a content.

## Holder

The holder is whoever has the credential and can show it. Here this is the agent.

## Reader

The reader is the principal. They have the credential from the agent and not from the build service. So they want to know whether the claims really come from there.

# Signature

A signature is a number that is calculated from the claims with a key. The build service adds it to the claims before it hands over the credential.

## Private key

The issuer signs with a private key. This key is a [secret](/agents/secret), which only its owner and chosen readers may know. So an outsider cannot make this signature.

## Verification

A public key belongs to the private key, and everybody may know it. With it, the principal checks whether the signature fits the claims. If even one letter has been changed, it no longer fits.

## False claim

A valid signature does not make a claim true. If the build service signs a false claim, the signature fits just as well.

## Shared key

If several people share a private key, the signature does not show which of them has signed.

## Unknown person

Even with a key that is not shared, a valid signature shows only that somebody has used it. The key is a number and does not say whose it is. The principal has to learn this in another way.

# Public key

There are two ways to find out whose key it is. Both begin with something that the principal already trusts.

## Known address

The build service can [publish its key at an address](https://www.w3.org/TR/cid-1.0) that the principal knows. The principal then has to trust beforehand that the issuer controls this address.

## Certificate

In a [certificate](https://www.rfc-editor.org/rfc/rfc5280.html), a trusted authority says whose key it is. The certificate is signed, too, so the principal needs the key of the authority and has to know it already. Then it is clear whose claims these are, but not whether they still count.

# Expiry

The expiry is the time after which a credential no longer counts.

## Revocation

A revocation ends a credential before its expiry. The credential is put on a list, and the principal can look there.

## Unchanged signature

Neither the expiry nor a revocation changes the signature, so it still fits. For this reason, the principal looks at the time and the list as well as the signature. The credential itself stays as it was signed, with every claim in it.

# Disclosure

A disclosure shows a claim to a reader, and not every claim is meant for every reader. But the agent cannot simply cross one out, because then the signature would no longer fit.

## Machine name

The build service can also claim on which machine the program was built. This claim is optional, and the principal does not need it. So the agent wants to keep the name of the machine hidden.

## Salted hash

A salted hash is calculated from a claim and a salt, which is a random text. The build service signs such hashes in place of the claims. Each claim gets a fresh salt. Without the salt, a reader cannot test a guess about the hidden name.

## Selective disclosure

In [selective disclosure](https://www.rfc-editor.org/rfc/rfc9901.html), the agent chooses which claims it shows. For each of these, it hands over the claim and its salt. The principal calculates the salted hash from them and looks for it in the signed credential.

## Output

The agent shows the hash of the output. The principal needs it to compare the program with one that they build themselves.

# Repetition

In a repetition, the principal has the program built once more. In this way they can test the claim about the output and do not have to rely on the signature alone.

## Same inputs

The build has to be reproducible, which means that the same inputs always lead to the same output. Otherwise, a different result would not show that the claim is false.

## Same hash

The principal calculates the hash of the new output and compares it with the one in the credential. If the two are the same, this is evidence that the output is the same.

## Different commit

A comment is a note for people in the text of a program. If only a comment changes, there is a different commit, but the same program can come out. So the same output does not show which commit it was built from.

## Unknown history

The repetition therefore leaves two things unknown: the original commit and the builder. For these, the principal still needs the credential. It names the commit by its hash, but it does not say who made that commit.

# Commit

## Author line

A commit has an author line, which names its maker. Nobody checks this name, so it can be wrong.

## Signed commit

A commit can have a signature, too. In Git, this covers the author line and the tree, which is the list of what is in the folder. So neither can be changed later without being noticed.

## Key use

This signature, too, shows only that a key was used. It does not prove who the person is, and the name in the author line can be wrong even in a signed commit.

## GitHub

GitHub is a website for such versions. If somebody merges a change there, the commit gets a [signature of the platform](https://docs.github.com/en/authentication/managing-commit-signature-verification/about-commit-signature-verification). So the key is GitHub's own. If an agent is to be recognised by its key, somebody has to say that the key belongs to it.

# Agent

The principal can say this in a second credential. Now the principal is the issuer, and the subject is the public key of the agent.

## Claim

The claim says what the key may be used for. Here this is only a build request, which asks the build service for a build.

## Build request

The agent signs the build request with its private key. The build service checks the signature with the public key in the credential. So it sees that the request is made on the principal's behalf.

## Payment

A payment is another [effect](/agents/effect), a step that needs the principal's yes, and this credential does not cover it. The agent needs a separate approval that names the amount. A [policy](/agents/policy), a rule that decides many cases in advance, can also give it, once the principal has approved the policy.
