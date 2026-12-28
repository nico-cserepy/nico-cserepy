A page is everything that a [reader](/language/reader) can see at one web address.

# Dictionary

In the dictionary, a page can be a [web page](https://en.wiktionary.org/wiki/page) or [what is found at one web address](https://www.merriam-webster.com/dictionary/page). This is the sense chosen here. A page can also be a [leaf of a book](https://en.wiktionary.org/wiki/page) or a [block of a computer's memory](https://www.merriam-webster.com/dictionary/page). These two senses are not meant.

The word with the nearest sense is *document*. Here a document is only the content of a page, without the things around it.

# Etymology

*Page* goes back to the Latin [*pagina*](https://en.wiktionary.org/wiki/page), which means a leaf of a book.

# Usage

Other people use the word as well, each for a purpose of their own.

## Site

Wikipedia describes a website as [pages that are linked to each other](https://en.wikipedia.org/wiki/Web_page). So the site is the whole, and a page is one part of it.

## Accessibility

WCAG 2.2 is a set of rules that help people with a disability to use the web. There a page is what belongs to [one address, including the pictures](https://www.w3.org/TR/WCAG22).

## YouTube

YouTube is a website for videos. The page of a video can also show a [transcript](https://support.google.com/youtube/answer/15930243), which is the spoken words in writing.

# Address

The example is an article on the web. At its address, the reader finds more than the article. There is also a menu, an advertisement and a cookie banner, which asks whether the site may store small files on the reader's computer. All of this is visible, so all of it belongs to the page.

## Different advertisement

On the next visit, a different advertisement stands beside the article. Now it is a different page, because something else is visible. But it is still the same document, because the words of the article are the same.

# Content

The content is the connected words of the author, in the example the sentences of the article. The document has exactly these words.

An [agent](/agents) can write a summary of the document. The summary is in the agent's words and not in the author's, so it does not take the place of the document.

# Menu

A menu leads to other pages. It can contain the same words as the article, but in the menu they are separate links. They are not connected, so the menu is not content.

## Unfiltered view

A filter is a program that leaves out what is not content, such as the menu. If the [principal](/agents/principal) asks for the menu, the agent uses the unfiltered view, which shows the page with nothing left out.

# Advertisement

An advertisement consists of sentences, too, so it can look like content. Whether a passage is one is left to the agent's judgment.

An advertisement can also stand in the middle of the article. If the agent reports its promise as something that the article says, this is a false attribution. The author of the article has promised nothing.

# Picture

Sometimes the main point of an article is in a picture, for example in a diagram. A summary made only from the words would miss it. So the summary contains a notice that the picture has been left out.

# Element

```rust
!(machine || control || role || hidden || anchor || mark)
```

An element is one part of a page, such as a paragraph or a button. The filter keeps an element if this [statement](/language/statement) is true. The sign `!` means “not” and `||` means “or”. So a single yes among the six words is enough for the element to be rejected.

## Machine

`machine` is true for an element that is not made of prose. Some of these hold instructions or information for the browser, the program that shows the page: `head`, `script`, `style`, `template` and `noscript`. Others hold pictures, sound or something from elsewhere: `svg`, `canvas`, `video`, `audio`, `iframe` and `object`.

## Control

`control` is true for an element that the reader uses and does not read as prose. These are a button, a form field, a dialog, which is a small window with a question, and `nav`, which holds a menu. The footer at the bottom of the page counts as a control, too.

## Role

A role is a word in an element that says what the element is for. `role` is true for `navigation`, `menuitem`, `tab`, `search`, `dialog`, `button` and `contentinfo`. In this way, the filter also finds a button that was built from an ordinary element.

## Textbox

The role `textbox` is not in this list, so it is allowed. A sample of code can stand in a textbox, and it would otherwise be lost.

## Hidden

Every element begins with an opening tag, which says what kind of element it is. `hidden` is true if this tag contains `hidden`, `aria-hidden`, `display: none` or `visibility: hidden`. Only the tag counts. If an article explains the word `hidden` in its prose, the prose is kept.

## Anchor

An anchor is a link that marks a place on the page. `anchor` is true if the link consists of a lone sign, which is `¶`, `§` or `#`. In the middle of a sentence, such a sign is not a link, so it stays.

## Mark

A mark is a word with which the site itself labels an element. `mark` is true for `interface`, `noprint`, `print-hidden`, `data-nosnippet`, `mw-portlet` and `mw-editsection`. For example, `noprint` says that the element is left out when the page is printed.

## Rejection

If an element is rejected, its descendants are rejected as well. These are all the elements inside it, for example the links in a menu. The rejection ends where the element ends. So the prose after the controls is kept, even if the article begins right below a row of buttons.

# Video

```rust
reject || (watch && (show || metadata || segment)) || (!watch && (listed || address))
```

A website for videos has little prose, so it has a line of its own. An element is kept if this line is true. The sign `&&` means “and”. `watch` says whether the page is the one on which a single video is watched. The other words stand for the elements that are kept.

## Cookie button

`reject` is the button that refuses the cookies. It is kept on every page, because the banner can appear on any of them.

## Watch page

On the watch page, three things are kept. `show` is the button that shows the transcript, and `segment` is one piece of the transcript. `metadata` is the information about the video: its title, channel, description and chapters. The comments and the suggestions for other videos are excluded.

## Other page

On any other page, such as a list of videos, the links to the videos are kept. `listed` is true for a title in the list that is a link. `address` is true for a link whose address leads to a watch page.

## Address

```rust
id.len() == 11
```

The address of a watch page starts with a fixed beginning, the prefix. After it comes the `id`, which stands for one video. This line says whether the `id` is 11 characters long. `address` is true only if the prefix is there and this line is true as well.

## Buttons

An agent needs the buttons, for example to open the transcript, but the filter under “Element” rejects them. So they are collected before the filter and put in a separate list, which skips it. This list contains only controls and no prose, so it cannot be mistaken for content.
