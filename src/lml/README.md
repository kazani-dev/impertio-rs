# Lisp Markup Language

LML is intended to be a simpler-to-implement version of [Wak](../wak/README.md), making using of Lisp as the expression language.

## Block Syntax

### Substitution

```
Hello, #user.name!
```

### Headings

```
= Awa
== Wawa
=== Gwah
==== Weh
===== Gwawa
====== Waow
```

### Raw

~~~md
```py
print("Hello, world!")
```
~~~

```md
~~~py
print("Hello, world!")
~~~
```

### Images

`#(image "https://static.kazani.dev/favicon.ico")`

### Tables

```
| Left | Left | Center | Right |
| ---- | :--- | :----: | ----: |
| awa  | wawa | gwah   | weh   |
| wawa | gwah | weh    | awa   |
```

```lisp
#(table
  columns: ["Left" "Left" "Center" "Right"]
  alignments: [:left :left :center :right]
  [
    ["awa" "wawa" "gwah" "weh"]
    ["wawa" "gwah" "weh" "awa"]
])
```

## Inline Syntax

### Italics

`/awa/`

### Bold

`*awa*`

### Underline

`__awa__`

### Strikethrough

`~~awa~~`

### Code Snippet

~~~md
~awa~
`awa`

```lang awa```
~~~
```md
~~~lang awa~~~
```

### Links

```md
[label]()
```

## Markup Features

### Footnotes

`^[awa]`
`^[awa]: https://kazani.dev`

## Types

### String

### Number (Fraction)

### Bool

### List

```
[a b c]
```

### Map

```
{
  a: b
  c: d
  e: f
}
```

### Null

`null`

### Node

`(node "p")`

### Atom

`:atom`
