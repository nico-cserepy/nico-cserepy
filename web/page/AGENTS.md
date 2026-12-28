A page is everything that can be seen at one web address.

# Etymology

*Page* goes back to the Latin [*pagina*](https://en.wiktionary.org/wiki/pagina#Latin), which means a written leaf.

# Dictionary

In the dictionary, a page can still be the [leaf of a book](https://en.wiktionary.org/wiki/page). It can also be a [block](https://www.merriam-webster.com/dictionary/page) of a computer's [memory](/computer/memory). These two senses are not meant.

Here a page is a [web page](https://en.wiktionary.org/wiki/page), which is found at [one web address](https://www.merriam-webster.com/dictionary/page). The word with the nearest sense is *document*. A document is only the content, while a page is everything that can be seen at the address.

# Usage

Other people draw the line around a page in a similar way, or speak of what lies around it and on it.

## Accessibility

A website is accessible if people with disabilities can use it, too. The guidelines for this count as one page what comes from [one address](https://www.w3.org/TR/WCAG22), together with its pictures. This is the sense chosen here.

## Website

A website is a group of [pages with a common domain](https://en.wikipedia.org/wiki/Website). A [domain](/web/domain) is the name that their addresses share. So a page is one part of a website and not the whole.

## YouTube

YouTube is a website for videos. The page of a video can also show its [transcript](https://support.google.com/youtube/answer/15930243), which is the spoken words in writing.

# Address

The example is an article on the web. A [reader](/language/reader) who opens its address sees the article, but also a menu and a cookie banner. A menu is a list of [links](/web/link). A cookie banner asks whether the website may store small files in the [browser](/web/browser). All of this belongs to the page, because it is visible at the address.

## Different advertisement

The same address can show a different advertisement the next time. Then not everything visible is the same, so it is a different page. It is still the same document.

# Content

A document stays the same as long as its words are the same. These words are the content of the page. In the article, they are the connected words of the author, which form sentences and paragraphs.

## Summary

An [agent](/agents) is to summarise the article for its [principal](/agents/principal), the person for whom it acts. The summary is made from the content and not from the whole page. So the agent has to separate the article from what stands around it.

# Menu

The words alone do not show the difference, because a menu can contain the same words as the article. In the menu, however, they are separate links. Nobody has connected them into a sentence.

## Request for the menu

Sometimes the principal asks about the menu itself. Then the agent uses the unfiltered view, in which nothing has been left out. For the summary, a filter removes the menu first.

# Element

```rust
!(machine || control || role || hidden || anchor || mark)
```

An element is a part of a page in HTML, the language in which web pages are written. The filter applies this [statement](/language/statement) to each element. The sign `!` means “not”, and `||` means “or”. So an element stays only if none of the six words is true for it.

## Machine

`machine` is true for elements that are meant for the browser or hold something other than prose. These are `head`, `script`, `style`, `template`, `noscript`, `iframe`, `object`, `svg`, `canvas`, `audio` and `video`.

## Control

`control` is true for elements with which a reader operates the page. Among them are a button, a form field, a `dialog` and `nav`, which holds links for finding the way. The `footer`, the block at the end, counts as well.

## Role

An element can also state its role, which says what it is used for. `role` is true for `navigation`, `menuitem`, `tab`, `search`, `dialog`, `button` and `contentinfo`, the role for information about the page. A textbox is allowed, because it can contain a code sample.

## Hidden

`hidden` is true if the opening tag says that the element is not shown. The opening tag is the beginning of an element, with its name and its settings. Four settings count: the attribute `hidden`, `aria-hidden`, `display: none` and `visibility: hidden`. If such words stand in the prose, they are allowed, because there they hide nothing.

## Anchor

An anchor is a link to a place on a page. `anchor` is true if it consists of a lone sign, which can be `¶`, `§` or `#`.

## Mark

Some websites mark the parts that do not belong to the content. `mark` is true for the marks `interface`, `noprint`, `print-hidden`, `data-nosnippet`, `mw-portlet` and `mw-editsection`. The last two come from MediaWiki, the program behind Wikipedia.

## Rejection

If an element is rejected, its descendants are rejected with it. These are all the elements inside it, such as the links in a menu. Prose that comes after the controls stays.

# Advertisement

None of the six words asks whether an element is an advertisement. So an advertisement can still stand among the words of the article. To recognise it, the agent needs its own judgment.

## False attribution

If the agent takes the advertisement for a part of the article, the summary attributes its claims to the author. The principal then believes that the author has said something that only the advertisement says.

# Picture

An advertisement can put too much into the summary, and a picture can leave a gap in it. The main point of an article may be in a picture, for example in a chart. If the summary does not include it, the agent adds a notice that the picture has been omitted.

# Video

```rust
reject || (watch && (show || metadata || segment)) || (!watch && (listed || address))
```

The main point can also be in a video. A page with videos has a statement of its own, and what it says yes to is kept. The sign `&&` means “and”. `watch` is true on a watch page, where a single video is played.

## Cookie button

`reject` is true for the button with which somebody refuses cookies. It is kept on every page, whether `watch` is true or not.

## List

On any other page, videos can stand in a list. `listed` is true for a title in this list that is a link. The title tells the agent which video it is, and the link leads to the watch page.

## Video address

```rust
id.len() == 11
```

`address` is true for a link to a watch page. Such a link begins with the prefix that all watch pages share. It also contains the id, which stands for one video only. The line says yes if the id is eleven characters long.

## Watch page

On the watch page, `metadata` is true for the title, the channel, the description and the chapters, which are the parts of the video. `segment` is true for a piece of the transcript. Comments and suggestions for other videos are excluded.

## Transcript button

`show` is true for the button that shows the transcript. Without the transcript, the agent has only words about the video and not the words spoken in it.

## Separate list

The filter for articles rejects buttons, but the agent needs some of them. So the buttons are collected before the filter, in a separate list that skips it. This list contains only controls and no prose, so nothing in it is taken for content.
