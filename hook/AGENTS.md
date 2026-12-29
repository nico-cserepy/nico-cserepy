[Githooks](https://git-scm.com/docs/githooks) is a page in the manual of Git, the program that keeps the versions of files.
It shows the hook at work inside one tool, and it lists the steps at which Git calls a program that somebody has put there.
For example, pre-commit runs before a commit, which is a saved version of the files, and post-commit runs after it.
The word of this dictionary goes further than Git and holds for any program that calls a hook, but it leaves out the rule that a hook before a step can stop the step while a hook after it can only react.

[React Hooks](https://react.dev/reference/react/hooks) is a page in the manual of React, a library of ready code for building the parts of web pages that people see and click.
It shows the word as the name for a function, a small named piece of code, which a part of a page calls itself to use an ability of React, for example to remember a value.
The word of this dictionary parts from it in the direction of the call, because in React the author's own code calls the hook, and such functions do not come in here.

[Hook](/hook)
A hook is a program that another program starts automatically at a fixed step of its own work, so that nobody has to call it.

[Etymology](/etymology)
The word comes from Old English hoc, a bent piece of metal that catches or holds something.
In computing it came to mean a place in a program where another program can be hung in.
That place itself is not meant here.
The sentence at the beginning of a text that catches attention is not meant either.

[Program](/program)
It is started by another program and not by a human.
It runs each time the other program reaches the fixed step.

[Reader](/reader)
One example of a hook is the program main.rs beside this page, which runs when an agent has finished its reply.
The ending .rs shows that the file contains code in the programming language Rust.
This example hook gives the reply to a reader, which finds the sentences that say what a word means.

[Proposal](/proposal)
The example hook turns each word that the reader found into a proposal.
It makes the folder of a new word, or changes the page that is already there.
So the agent only replies in ordinary sentences and needs to know nothing about files, versions or proposals.

[Commit](/git/commit)
The example hook stores the page as a commit, which is a saved version of the files.
The message of the commit, a text that is saved with it, is what the reply says around the definition, such as the reason.
The example hook refuses only something private and a comment in code, which is a note that the computer skips.
An ordinary reply passes and changes nothing.

[Rust](/language)
```rust
program
```

[WGSL](/language)
```wgsl
program
```
