A captcha is a test with which a [page](/web/page) asks whether its visitor is a human.

# Etymology

*Captcha* is made up of the [initials of a longer phrase](https://en.wiktionary.org/wiki/CAPTCHA), and this phrase contains the words *Turing test*. A Turing test asks whether a machine can be told from a human by its answers.

# Dictionary

In the dictionary, a captcha is a [test of whether a user is human](https://en.wiktionary.org/wiki/CAPTCHA). It is there to [prevent spam](https://www.merriam-webster.com/dictionary/captcha), which is unwanted messages in large numbers. Both senses are meant here: the first says what is tested, and the second says why.

The word with the nearest sense is *password*. A password is a secret word that gives [access](https://www.merriam-webster.com/dictionary/password). It has to do with the visitor's identity, that is, who they are. A captcha only asks what they are, a human or not.

# Usage

Other people meet the captcha from different sides. Some build it into a page, some hide it, and some ask whom it keeps out.

## Widget

reCAPTCHA is a captcha from Google. Its instructions show how a website puts it [into a form as a widget](https://developers.google.com/recaptcha/docs/display). A form is a part of a page with fields to fill in, and a widget is a small ready-made part.

## Browser

Turnstile is a service from Cloudflare. It can [check silently](https://developers.cloudflare.com/turnstile/concepts/widget) in the [browser](/web/browser), the program that shows the page. Then the visitor has nothing to do.

## Accessibility

The W3C, which publishes standards for the web, looks at the captcha from the side of [people with a disability](https://www.w3.org/TR/turingtest). For them, the test can be a barrier although they are human. So it matters in which form a captcha asks its question.

# Question

The example is an [agent](/agents) that looks something up on a page for its [principal](/agents/principal), the one for whom it acts. Instead of the text, a captcha appears. It asks whether the visitor is a person.

A field for a password is no captcha, because it asks for an identity. The question of a captcha has several forms.

## Puzzle

One form is a puzzle with distorted letters. The visitor has to read them and type them in.

## Tick box

Another form is a tick box, a small square that the visitor marks with a click.

## Browser

In a third form, the page silently checks the browser and asks the visitor nothing. The other two forms want an answer from a person, and the agent is none.

# Stop

So the agent stops. It does not click on the captcha, and it does not solve the puzzle. Nor does it take a bypass, which is a way around the captcha. All this holds even if the agent is able to do it.

The page is still waiting for an answer, and somebody else has to give it.

# Handover

The agent hands the captcha over to the human principal, and the human principal answers it. Another agent can be a principal, too, but its answer would not be that of a person.

## Wait

During this time, the agent waits. When the page accepts the answer and lets the visitor through, the passage is confirmed. Then the agent resumes its task.

## Ban

A website can also forbid the visit of an agent. The principal's answer does not override such a ban.

If there is no ban, the handover can begin as soon as the principal knows about the captcha.

# Browser

The principal does not have to hear of every captcha, because a silent check can end without them. So the browser in which the agent opens the page waits first, for 30 seconds.

## Silent pass

If the check is passed in this time, nobody is interrupted.

## Unanswered

If the captcha is still unanswered after this time, the principal gets a notice. Now the handover to the human begins.

## Every page

A captcha can appear on any page. So the browser looks at the title and the address of every page, and from these two it has to recognise the captcha.

# Detection

```rust
back && (path.contains("captcha") || path.contains("/sorry/")) || notice || asked
```

This [statement](/language/statement), a line in the programming language Rust, says whether a page is taken for a captcha. The sign `&&` means “and”, and `||` means “or”. There are three ways to a yes: the address, a notice in the title, or a question in the title.

The first way is the part before `|| notice`. `path` is the middle of the address, after the name of the website. It has to contain the word *captcha*, or the word *sorry* between two slashes. This alone is not enough, because `back` has to be true as well.

## Back

```rust
["=http", "=/", "=%2F", "=%2f"].iter().any(|sign| query.contains(sign))
```

`query` is the end of the address, after the question mark. There a captcha can carry a return address, to which the visitor goes back afterwards. `back` is true if `query` contains at least one of the four beginnings of such an address.

`%2F` is another way to write a slash. Capital and small letters count as different here, so `%2f` is in the list, too.

## Notice

```rust
within(title.trim_matches([' ', '.', '…', '!']), &notices)
```

The second way is a notice that stands in the title in place of the title that the visitor expects. `within` asks whether a text is in a list, and `notices` is the list of the known notices. Capital and small letters count as the same.

## Title

```rust
["just a moment", "one moment, please", "checking your browser", "checking your browser - recaptcha", "vercel security checkpoint", "jstor: access check"]
```

These titles ask the visitor to wait or announce a check.

```rust
["client challenge", "pardon our interruption", "access to this page has been denied", "captcha interception", "radware bot manager captcha"]
```

These announce an interruption, a refusal or the captcha itself.

## Trim

```rust
title.trim_matches([' ', '.', '…', '!'])
```

Before the comparison, spaces, dots and exclamation marks are removed from both ends of the title. So “Just a moment...” is found as well.

## Asked

```rust
question(part) || within(part, &["security check", "security verification"])
```

The third way looks at one part of the title. The answer is yes if this part is a question to the visitor. It is also yes if the whole part is “security check” or “security verification”, in capital or small letters.

## Parts

```rust
[" | ", " - ", " – ", " — "].iter().any(|sign| title.split(sign).any(asked))
```

A title can contain something else besides the question, such as the name of the website. A bar or a dash separates the two. This line cuts the title at these signs and looks at each part. One yes is enough.

What still has to be settled is when a part counts as a question to the visitor.

# Question test

```rust
only && visitor && (part.contains('?') || request)
```

The value of this line is the value of `question(part)`. It is yes if the part has only known words, speaks of a human or a robot, and contains a question mark or a request. A typical title is “Are you a robot?”.

## Words

```rust
part.split(|letter: char| !letter.is_alphanumeric()).filter(|word| !word.is_empty())
```

First the part is cut into words, at every sign that is neither a letter nor a digit. Empty pieces are left out. From “you're” come the two words `you` and `re`.

```rust
word.eq_ignore_ascii_case(one)
```

Then each word is compared with the entries of a list, and `one` is such an entry. Capital and small letters count as the same.

## Visitor

```rust
["human", "humanity", "person", "robot", "bot"]
```

`visitor` is true if at least one word of the part is in this list. In the example, it is `robot`.

## Request

```rust
["check", "checking", "confirm", "or", "prove", "sure", "verification", "verify", "verifying"]
```

`request` is true if at least one word is in this list. It takes the place of a missing question mark, as in “Verify you are human”.

## Only

```rust
["a","an","are","being","continue","if","is","it","let","making","not","please","re","real","s","that","the","this","to","us","we","whether","you","your"]
```

These are the small words. `only` is true if every word of the part is in this list or in one of the other two. A single unknown word is enough for a no.

The test compares words and does not understand them, so it can be wrong.

# Mistake

A mistake is possible in both directions. The browser can take something else for a captcha, and it can miss a real one.

## Article

An article can have a title that is only such a question. Then it is taken for a captcha, although it is none. If the question in the title has extra words, `only` is false, and this mistake does not happen.

## Other language

The lists contain English words. If the title is in another language, the captcha can be missed. The agent then has to notice it without help, and it stops all the same.

## Inline form

A captcha can also stand inside a form on an ordinary page. The title and the address belong to this page and show nothing. Here, too, the agent itself has to stop.

## Direct fetch

The agent can fetch a page directly, without the browser. Then nothing looks at the title and the address for it. If a captcha comes back instead of the text, the agent stops.
