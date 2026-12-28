A policy is a rule that says in advance what to do in every case that it covers.

# Etymology

*Policy* goes back to the Greek [*politeia*](https://en.wiktionary.org/wiki/policy), which means *government*.

# Dictionary

In the dictionary, a policy can be a [rule of conduct](https://en.wiktionary.org/wiki/policy), which says how somebody should act. This is the sense chosen here, and the first sentence of this text adds that the rule holds for every case that it covers. A policy can also be an [insurance contract](https://dictionary.cambridge.org/dictionary/english/policy), which is not meant.

The word with the nearest meaning is *plan*. A plan is made for one case, but a policy is made for every case of its kind.

# Usage

Other people use the word for a rule, too, but their rules are about other things.

## Browser

A [browser](/web/browser) is the program with which people visit websites. A website can give it a content security policy, which says [which resources it may load](https://developer.mozilla.org/en-US/docs/Web/HTTP/Guides/CSP), for example pictures.

## AWS

AWS is a service that lets its customers use computers over the internet. There a policy sets [permissions](https://docs.aws.amazon.com/IAM/latest/UserGuide/access_policies.html), so it says what somebody may do.

## Kubernetes

Kubernetes is a system that runs programs on many computers. There a network policy says [which traffic is allowed](https://kubernetes.io/docs/concepts/services-networking/network-policies) in the network.

These three rules are made for computer systems. Here, a policy tells an [agent](/agents) what it may do for its [principal](/agents/principal), the one it acts for.

# Proposal

The example is an agent that offers its principal a [proposal](/agents/proposal), a complete [page](/web/page) about one word. The proposal has another [reader](/language/reader), too: an outside reviewer, who is paid for each review.

Each of these payments is an [effect](/agents/effect), a step that needs the principal's yes. So the agent would have to ask before every review, unless the principal has already decided.

# Plan

The principal could decide about a single review. That would be a plan, and for the next review the agent would have to ask again.

With a policy, the principal decides about every case in advance. The policy is a rule that names the action, here the payment for a review. But the agent may follow it only once the principal has approved it.

# Approval

The principal is the owner of the [repository](/git/repository), the place where the proposals and their versions are kept. They approve the policy in advance and in their own words.

The approval names the reviewer. It also sets a price limit, which is an amount of money. For each word, it allows one payment, and this is for the first review.

## Signature

The principal signs the approval with a key that is already known. This makes it a [credential](/agents/credential), a signed statement, and others can check that it comes from the principal.

## Merge

The merge is the step with which the principal accepts the text of a proposal. If the proposal names a [publication](/web/publication), which makes the text open to everybody, the merge approves this as well. It does not approve a payment. Every other effect needs a separate approval, too.

## Covered case

Once the policy is approved, a covered case needs no further yes. What remains for the agent is to decide in each case whether the policy covers it. For the price, a single line gives the answer.

# Price

```rust
fee <= limit
```

`fee` is what the reviewer asks for one review, and `limit` is the amount in the approval. Both are in the same currency. The sign `<=` means “at most”, so this [statement](/language/statement) says whether the price is covered.

If the fee is equal to the limit, it is still covered. If it is higher, the agent asks the principal. The line can also be tested by a program before the money is paid.

# Payment

This program is called the guard. It tests the price and refuses the payment in two cases: if the fee is above the limit, and if there is no approval.

The guard makes no decision of its own. So it does not take from the agent the question of when to use the policy and when to ask.

# Agent

The agent uses the policy for every proposal about a new word. The first review of this word is a covered case, so the agent pays for it without a question.

## Question

A second review of the same word is not covered, because the policy allows only one payment for each word. A review by another reviewer is not covered, either, because the approval names only one. In both cases, the agent asks the principal.

## Draft

The reviewer is an outsider. The policy covers the payment to them, but it does not allow the agent to show them a draft. For that, the agent needs a separate approval. If the principal wants the policy to cover more, they have to change it.

# Change

A changed policy needs the principal's signature again. Until the principal has approved the change, the old limit holds, even if a higher one has already been proposed.

## Withdrawal

The principal can also withdraw the policy. Then it no longer covers any case, and the agent has to ask a new question before a payment.
