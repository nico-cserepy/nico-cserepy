A group is a [part](/part) of the world made up of parts whose order does not matter.  
In a compute shader a workgroup brings together runs so each [invocation](/invocation) can share [memory](/memory) with the others.  
[limit](/limit): [Number](/number) `((members + size) - 1) / size` of groups that reach all members.  
The [definition](/definition) behind a [name](/name) can tell a reader which parts belong to the group.  
A [shader](/shader) sets the [number](/number) of runs in each workgroup to 64 with `@workgroup_size(64)`.  
In the last group a run has no [work](/work) if its [place](/place) falls beyond the last member.  
For example, a group can include everyone who played a given [role](/role) in any [event](/event).  
The term comes from a word for something round and meant figures together in paintings in the 1690s and related items by 1736.

[code](/code)  
```rust
((members + size) - 1) / size
```
