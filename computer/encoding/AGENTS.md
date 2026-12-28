An encoding is a rule that says which bytes stand for the characters of a text.

# Dictionary

In the dictionary, an encoding can be the way in which [symbols are turned into bytes](https://en.wiktionary.org/wiki/encoding). This is the sense chosen here. It can also be the [conversion](https://dictionary.cambridge.org/dictionary/english/encoding) of something into another form. This sense is not meant.

The word with the nearest sense is [*decoding*](https://en.wiktionary.org/wiki/decoding). It goes the other way, from the bytes back to the characters.

# Etymology

*Encoding* is made up of [*encode* and the suffix *-ing*](https://en.wiktionary.org/wiki/encoding). A suffix is an ending that makes a new word out of another.

# Usage

Other people use the word as well, and not always for characters.

## Unicode

Unicode is a standard that gives each character a number. UTF-8 is an encoding that writes these numbers as bytes. If texts are sorted by their bytes in UTF-8, the [order is the same](https://www.rfc-editor.org/rfc/rfc3629.html) as by the numbers of their characters. This is the sense chosen here.

## Browser

A [browser](/web/browser) is a program that shows web pages. It offers these pages a tool called [`TextEncoder`](https://developer.mozilla.org/en-US/docs/Web/API/TextEncoder), which turns a text into bytes in UTF-8. This is the sense chosen here, too.

## HTTP

HTTP is the set of rules by which a browser fetches a page. There, the [content encoding](https://developer.mozilla.org/en-US/docs/Web/HTTP/Reference/Headers/Content-Encoding) says how the content was compressed, for example with gzip. This is another meaning, because gzip turns bytes into other bytes and knows nothing of characters.

# Spelling

The example is the word *tea*. A byte is a small number from 0 to 255, and in UTF-8 each of these three letters is one byte. The bytes are often written in hexadecimal digits, which are the digits from 0 to 9 and the letters from `a` to `f`. Two of them make one byte, so *tea* is `746561`.

## Comparing and storing

A computer stores a text as its bytes. It also compares two texts by their bytes: they have the same spelling if all the bytes are the same.

## Sending

When a text is sent, its original spelling is sent. So the receiver gets the characters as they were written.

## Meaning

The bytes record the spelling and not the meaning. *Tea* can be a drink or a meal, and the bytes are the same for both. To say which one is meant, one can give the [hash](/git/hash) of its definition, a number calculated from the text of the definition.

# Padding

Padding fills a short text up to a fixed width. Here the width is 4 bytes. *Tea* has only three, so a zero is added at the end, and the result is `74656100`.

## Null character

The null character is an invisible character whose only byte is a zero. If it were allowed, *tea* with a null character at the end would also be `74656100`. Two different texts would then have the same bytes. So the null character is forbidden in a text with padding.

# Length

The length is the number of bytes in a text, without any padding. For *tea* it is 3. It is not always the number of characters, because some characters need more than one byte.

## Long string

A string is a row of characters. A long string does not fit into the fixed width. It is recorded by its start and its length instead. The start is the place in [memory](/computer/memory) where its first byte lies.

## Null character in a string

A string with a null character is recorded by its start and its length, too. The length says where the string ends, so a zero at the end is not mistaken for padding.

# Order

Texts are put in order by their bytes. The comparison begins on the left, and the leftmost byte that differs decides. So *ab* comes before *ba*, because the byte of *a* is 97 and the byte of *b* is 98.

## Unsigned byte

An unsigned byte is never negative. It counts from 0 to 255. If the upper half were read as negative numbers, a letter such as *é* would come before *a*.

## Prefix

A prefix is the beginning of a longer text. If all its bytes are the same as there, the prefix comes first. So *a* comes before *ab*.

## Little-endian

Several bytes can be read together as one number. In little-endian, the first byte counts least. For *ab*, this gives 97 + 98 * 256, which is 25185. For *ba*, it gives 98 + 97 * 256, which is 24930. Now *ba* has the smaller number, so these numbers give the wrong order.

## WGSL

WGSL is a language for programs that work on a [graphics card](/computer/graphics-card). It puts the [lowest part of a number in the first byte](https://www.w3.org/TR/WGSL), so it is little-endian. Four bytes packed into one number can be tested for equality in a single step. For the order, the bytes have to be compared from the left.

# Accent

```rust
left.as_bytes() == right.as_bytes()
```

An accent is a mark on a letter, such as the acute accent on *é*. This letter can be written in two ways that look the same. The [statement](/language/statement) asks whether both have the same bytes. `as_bytes` gives the bytes of a text, and `==` means “is the same as”. The answer is no.

## Composed

`left` is the composed form. The letter and its accent are one character, and its bytes are `c3a9`.

## Decomposed

`right` is the decomposed form. It consists of two characters, the letter *e* and an accent that is added to it. The bytes are `65cc81`.

## Normalization

Normalization brings [both forms into the same one](https://www.unicode.org/reports/tr15), so that their bytes become equal. Here it is avoided. The two forms therefore remain two different spellings.

# Number

A program can give each text a number of its own and then work with the numbers. For example, *tea* could get the number 0. Such a number is not calculated from the bytes, so it is not an encoding.

## Run

The number is local, which means that it holds only within one [run](/computer/run), a single computation. Elsewhere, 0 can stand for another text.

## Export

The number is not exported, so it never leaves the run. Whoever gets a result from the run needs the text itself.
