A kernel is a [shader](/shader) that computes a result from one or more inputs outside the pipeline that draws pictures.

1. A [buffer](/buffer) can hold the result until the next [step](/step) reads it.
2. The kernel sets the [number](/number) of invocations in each [group](/group).
3. The [host](/host) must wait for the [work](/work) to finish before reading the result.
4. An [invocation](/invocation) can skip the work if its [place](/place) in the last group has no corresponding input.
5. A [pipeline](/pipeline) can select a kernel as the [program](/program) to run.
6. A kernel can test a [predicate](/predicate) on many inputs in [parallel](/parallel).
7. The term comes from the Old English word cyrnel for a grain and has meant the core of anything since the 1550s.
