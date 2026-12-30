↑ [group](/group)  
↑ [part](/part)  
↑ [change](/change)  
↑ [event](/event)  
↑ [act](/act)  
↑ [step](/step)  
**atomic**

An atomic [step](/step) is a change that others see either in full or not at all.

1. The term comes from the Greek word atomos for what nobody can cut.
2. Two invocations can read the same [number](/number) from shared [memory](/memory) and each add one before either writes.
3. If both write the same number, the [state](/state) after the second [act](/act) shows a change of only one.
4. A [program](/program) can count both changes if each [invocation](/invocation) adds one in a single atomic step.
5. If one atomic change must come before another, a separate [rule](/rule) must set their [order](/order).
