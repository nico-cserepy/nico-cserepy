[Step](/step) that happens completely or not at all so that no invariant can break in between.

1. [code](/code): [Step](/step) such as `atomicAdd(&count[0], 1)` that adds one to a shared number.
2. [commit](/commit): [Step](/step) that moves several branches together or none of them.
3. [Step](/step) that leaves no state in between that could break an [invariant](/invariant).
4. [memory](/memory): [Step](/step) with which many runs change one number without losing a change.
5. [order](/order): [Step](/step) that does not say which change comes first.
6. term: [Thing](/thing) that nobody can cut in Greek under the name atomos.
