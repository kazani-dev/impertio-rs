# Wak Markup Language

This is a parser for the Wak markup language. It's a shortening of a word I made up for my Avali language a while ago that means "language."

Wak is a cross between Org and Typst.

## Blocks

### Headings

```
= Heading 1
== Heading 2
=== Heading 3
==== Heading 4
===== Heading 5
====== Heading 6
```

### Substitution

```
#variable
#variable.gwah
```

### Functions

```
#quote(
    cite: "https://google.com",
)[
    A quote that is most definitely /not/ from Google.
]
```

### Subtext

```
-# subtext
```

## Inline Elements

```md
*bold* /italic/ `code` =verbatim=
~~strikethrough~~ __underline__
```