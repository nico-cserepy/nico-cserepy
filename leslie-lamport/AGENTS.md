↑ organism  
↑ [human](/human)  
**Leslie Lamport**

[Leslie Lamport](https://lamport.org) is the [human](/human) who showed how computers can agree on an order of events without a shared clock.

1. When computers run in [parallel](/parallel), Lamport calls an [event](https://lamport.org/pubs/pubs.html#:~:text=There%20is%20only%20a%20partial%20order) concurrent with another if neither could have influenced the other.
2. Lamport's [rule](https://lamport.org/pubs/pubs.html#:~:text=use%20of%20timestamps%20to%20provide%20a%20total%20ordering) gives each event a [number](/number) greater than the numbers of all events that could have influenced it.
3. Computers can build the same [queue](/queue) by agreeing on one [row](https://lamport.org/pubs/pubs.html#:~:text=ability%20to%20totally%20order%20the%20input%20requests) of requests that puts each cause before its effects.
4. Copies of a deterministic [program](https://lamport.org/pubs/pubs.html#:~:text=depends%20on%20its%20current%20state) that start in the same [state](/state) agree after processing the same requests in the same order.
5. Lamport favors a [proof](https://lamport.org/pubs/pubs.html#:~:text=one%20should%20always%20use%20state-based%20reasoning) that each step of a concurrent program preserves an [invariant](/invariant).
6. In Lamport's example, an invariant can [limit](/limit) the [work](https://www.youtube.com/watch?v=U719vQz-WFs&t=1247s) of a proof to the square of the number of processes.
