[Leslie Lamport](https://lamport.org) is the [human](/human) who showed how computers can agree on an order of events without a shared clock.

1. To prove that a condition always holds, Lamport favors a [proof](https://lamport.org/pubs/pubs.html#:~:text=one%20should%20always%20use%20state-based%20reasoning) that every step preserves the same [invariant](/invariant).
2. In one example this can [limit](/limit) the [work](https://www.youtube.com/watch?v=U719vQz-WFs&t=1247s) to the square of the process count while the possible orders grow exponentially.
3. His [rule](https://lamport.org/pubs/pubs.html#:~:text=use%20of%20timestamps%20to%20provide%20a%20total%20ordering) gives each event a [number](/number) larger than those of all the events that could have influenced it.
4. When computers run in [parallel](/parallel), Lamport calls an [event](https://lamport.org/pubs/pubs.html#:~:text=There%20is%20only%20a%20partial%20order) concurrent with another if neither could have influenced the other.
5. Every computer builds the same [queue](/queue) by putting requests in a [row](https://lamport.org/pubs/pubs.html#:~:text=ability%20to%20totally%20order%20the%20input%20requests) by number and breaking ties by sender in a fixed order.
6. Copies of the same [program](https://lamport.org/pubs/pubs.html#:~:text=depends%20on%20its%20current%20state) then agree after each request if they start in the same [state](/state) and each request determines the next state.
