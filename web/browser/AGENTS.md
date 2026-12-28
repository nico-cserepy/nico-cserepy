A browser is a program that turns what lies at a web address into a [page](/web/page) that somebody can see.

# Dictionary

In the dictionary, a browser can be a [web browser](https://en.wiktionary.org/wiki/browser) or, more generally, a [program for what is on a network](https://www.merriam-webster.com/dictionary/browser). This is the sense chosen here. A browser can also be [somebody who looks around in a shop](https://en.wiktionary.org/wiki/browser), and this sense is not meant.

The word with the nearest sense is *assistant*. An assistant gives an answer, while a browser delivers the page itself.

# Etymology

*Browser* is made up of *browse* and [a suffix](https://en.wiktionary.org/wiki/browser), which is an ending added to a word. *Browse* goes back to a word for a [young shoot](https://en.wiktionary.org/wiki/browse) of a plant.

# Usage

Other people use the word as well, or have a wider word for the same kind of program.

## Hypertext

Hypertext is text with links in it. The proposal for the web describes a browser as a program that shows [pages of hypertext](https://www.w3.org/Proposal.html). This is the sense chosen here.

## User agent

The standard for requests on the web speaks of a [user agent](https://www.rfc-editor.org/rfc/rfc9110.html). This word is wider: a browser is one, but so are other programs that send requests. A user agent can also run in the background.

## Headless browser

A headless browser works without a visible window. It is often used for [testing](https://en.wikipedia.org/wiki/Headless_browser) websites. It is a browser in the sense chosen here, because it builds the same page.

# Page

The example is an [agent](/agents) that looks something up on a page for its [principal](/agents/principal). The principal is working at the same computer. There are several ways to the page, and the agent begins with the one that disturbs the least.

## Public text

If the text is public, the agent fetches it first without opening a browser. Often this is enough.

## Script

A script is a small program inside a page. Sometimes the text appears only when the script has run. Then the agent uses WebKit, the part of a browser that loads a page and runs its scripts.

## Host browser

The host is the program in which the agent itself runs, and it can have a browser of its own. The agent may use this browser, but its window stays hidden.

## Personal browser

The personal browser is the one that the principal uses. The agent needs the principal's approval before it works there.

## Cloud browser

A cloud browser runs on somebody else's computer and is used over the network. It needs the principal's approval, too.

## Other browser

The same is true of any other browser: if there is no approval, the agent does not use it.

# Background

A page opens in the background if the window in front stays where it is. This is how the agent opens a page. It interrupts nobody, so the agent does not have to ask a question first.

## Choice

The page waits until the principal wants to see it. Whether and when they look at it is their choice.

## Wrong window

If a window comes to the front while the principal is typing, the next letters land in the wrong window. In the background this cannot happen.

## Sound

A page in the background makes no sound, because a sound interrupts as much as a window does.

## Delayed notice

A notice about a page can arrive late. By then the principal may be looking at another page and take the notice to be about that one.

## Local status

The agent keeps a status on the principal's computer, with a list of the pages that it has visited. The principal can inspect the list later, at a time that suits them.

# Front

```rust
principal_request || human_answer
```

The window in front lies above the others and receives what is typed. This [statement](/language/statement) says when the agent may bring the browser there. The sign `||` means “or”, so one of the two reasons is enough. Otherwise it is forbidden.

## Principal request

`principal_request` is true if the principal has asked to see the page in front. Then it is allowed.

## Human answer

`human_answer` is true if the page needs an answer that a human has to give. One case is a sign-in, which opens an [account](/web/account). Another is a captcha, a task with which a page tests whether a human is there. In both cases the browser may come to the front.

## Bypass

A bypass is a way around such a barrier. The agent does not bypass a login or a captcha, even if it knows how.

## Paywall

At a [paywall](/web/paywall), which keeps a text back until somebody has paid, the agent stops. A paywall alone is no reason to bring the browser to the front.

# Picture

An agent can also look at a page as a picture. It does this only if the picture matters for a decision.

## Video

If the page shows a video, the agent reads the transcript first, which is the spoken words in writing. If the decision depends on what can be seen, the agent looks at a frame, a single picture from the video.

## Notes

What the agent records in a repository about a page are notes in words. It puts no screenshot there, which is a picture of what the screen shows.

# Command

```rust
!(opens || script || driver)
```

A command is a line of text with which an agent starts a program. The sign `!` means “not”. So the answer is yes if the command does none of three things that can bring a browser to the front. If the answer is no, a warning follows.

## Opens

```rust
(web_address || html_file || browser_name) && !flag_g
```

`opens` is true for a command that opens something in the foreground. The sign `&&` means “and”. So the command has to name a web address, an HTML file or a browser, and `flag_g` has to be false. An HTML file is a page stored as a file.

## Flag

A flag is a short addition that changes what a command does. `flag_g` is true if the command has the flag `-g`. With it, the page opens in the background. If the flag is missing, the page opens in the foreground.

## Script

`script` is true for certain commands with `osascript`, a program that controls other programs. They open an address, make a new window or a new tab, activate the browser or make it the frontmost program.

## Driver

A driver is a program through which another program operates a browser. `driver` is true for `safaridriver` when it is started with a port, the number under which other programs reach it. The browser then has a visible window.

# Warning

The warning tells the agent that a command can bring a browser to the front. It does not block the command, so the agent itself has to do what is right.

## Requested window

If the principal has asked for the window, the agent may continue. In its next reply, it mentions this request.

## Read only

A command that only reads something from the browser is allowed and needs no warning. It opens nothing and moves no window.

## Script file

The warning sees only the command itself. If the step is in a script file, the command shows just the name of the file. This is a blind spot, so the agent has to notice the step without a warning.

## Tool window

A tool of the agent can open a window, too, without any command. Keeping this window out of the front is the agent's own duty.
