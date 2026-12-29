Memory is a [place](/place) where a computer keeps values it can find again by name or address.

1. An [atomic](/atomic) change to one shared [number](/number) lets other invocations see either the old number or the new one.
2. A [buffer](/buffer) can keep what one [step](/step) writes until the next step reads it.
3. In WGSL the invocations of a [kernel](/kernel) in one [group](/group) can share memory that starts at zero.
4. Within the [scope](/scope) of a variable, a program can use its [name](/name) to reach the value it holds.
5. Even with shared memory, a [processor](/processor) must wait for the [work](/work) that writes a result to finish before reading it.
6. A [shader](/shader) can keep a private value that only one [invocation](/invocation) sees.
7. If an [event](/event) changes several numbers, an invocation that reads the [state](/state) too soon can still see some old numbers and some new ones.
8. The term comes from the Latin word memoria for remembrance and has named part of a computer since 1946.
