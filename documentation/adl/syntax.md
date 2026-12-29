# ADL syntax reference sheet
This file contains all syntax for ADL and ADLS 1.0

## Rules
- ADL is case-sensitive
- Names are always written in snake_case, and start with a letter
- ADL ignores whitespace, except in quotes
- `$name` and `{name}` can go anywhere a value goes
- The order of settings, tokens, and defaults does not matter
- Two boxes in the same parent can't have the same name

## Files
### Folders
Here's a really simple chat app:
```
chat_app.adl        where the app starts
chat_app/           boxes inside the app
    home.adl        a box
    home/           boxes inside home
        chat.adl
styles/             how the boxes look
    colors.adls
assets/
    pictures/       pictures boxes can use
        plane.svg
```

### ADL files
The smallest app you can make is one file, `hi_app.adl`:

```adl
ADL 1.0

hi_app [
    hi: box [ text: "hi" ],
]
```

Every box has the same shape:

`name: header [ inside ]`

The header is what the box is, and the inside is what it has.

A box can have its own file, with the same name as the box.
Its parent only says where it goes:

```adl
home: row [
    .friends,
    .chat,
]
```

### ADLS files
An ADLS file holds one or more styles, and goes in `styles/`:

```adls
ADLS 1.0

danger [
    text_color: #c92f2f,
]

success [
    text_color: #11ff00,
]
```

Every style has the same shape:

`name [ inside ]`

The inside is the settings the style changes.

### Paths
```
/folder/folder.file.style
```

- `/` is a folder
- the first `.` is a file inside of a folder
- the second `.` is a style inside of a file

Boxes and assets stop at the file. With no folder, a path starts at the first `.`:

| Path | Points to |
|---|---|
| `.home` | `home.adl`, in the folder of the box it's in |
| `style(.colors.danger)` | `danger`, in `styles/colors.adls` |
| `style(/cute.colors.danger)` | `danger`, in `styles/cute/colors.adls` |
| `picture: .plane` | `assets/pictures/plane.svg` |
| `picture: /cute.plane` | `assets/pictures/cute/plane.svg` |

A name with no `/` or `.` comes with ADL, or is a nickname, like `style(pill)`.

### comments
Everything after `//` on a line is a comment, except in quotes.

`hi: box [] // a basic box`

`///` is a documentation comment. It goes on the line above a name, and shows when you hover over that name.

```adl
tokens [
    /// An extra round corner
    extra_round: 150,
]
```

## The app
### The app box
The app has no header, and holds one box.

`name [ inside ]`

### defaults
`defaults` changes what ADL's own names mean. Goes above the app box.

```adl
defaults [
    text_size: heading,
    text_size [ heading: 28 ],
]
```

- `:` changes a default
- `[ ]` changes the value of a default

### tokens
`tokens` gives values your own names, and can group them. Goes above the app box.

```adl
tokens [
    corners: 14,

    colors [
        cream: #ffe9df,
    ],
]
```

- A token is a color, number, or words
- `$name` is a token
- `$group.name` is a token in a group

## Boxes
The box outside is the parent, and the ones inside are its children.

`box`, `button`, `input`, `canvas` can't hold other boxes.

`row`, `column`, `layers`, `list` can hold other boxes.

### box
Contains words or a picture. Can't hold other boxes.

`title: box [ text: "Friends" ]`

### button
A box you can press. Holds words or a picture.

`click: button [ text: "Click me" ]`

### input
A box you type in. Holds placeholder text.

`type_here: input [ placeholder: "type here" ]`

### canvas
An empty box that the program can draw in.

`snow: canvas []`

### row
Boxes side by side.

```adl
letters: row [
    a: box [ text: "a" ],
    b: box [ text: "b" ],
]
```

### column
Boxes stacked on each other.

```adl
letters: column [
    a: box [ text: "a" ],
    b: box [ text: "b" ],
]
```

### layers
Boxes in front of each other, with the last on top.

```adl
letters: layers [
    a: box [ text: "a" ],
    b: box [ text: "b" ],
]
```

### list
Makes one box for each thing the program gives it. Holds one box.

```adl
messages: list [
    message: box [ text: {message} ],
]
```

- `{message}` is filled in by the program
- If `{message}` is empty, its box isn't made
- Needs `scroll` to go past the edge of its parent

## Header
A header starts with the kind of box. Everything after it is optional, in any order:

| Word | What it sets |
|---|---|
| `share` | how much room it gets |
| `aspect_ratio`, `fit_contents`, `max_width` | its size |
| `align` | where it sits |
| `scroll` | which way it scrolls |
| `style` | how it looks |

### style
One or more styles. The last style wins.

A style can get a nickname at the top of the file.

```adl
round: style(.extra_round.pill)

hi: box, style(round) []
```

### share
How much space of the parent it gets.

```adl
letters: row [
    a: box, share(3) [ text: "a" ],
    b: box [ text: "b" ],
]
```

- `a` gets three times as much room as `b`
- Without a share, it's 1

### aspect_ratio
Locks the shape of a box, as width to height. Can't be used with `fit_contents`.

`video: box, aspect_ratio(16:9) []`

### fit_contents
Makes a box only as big as what's in it.

`send: button, fit_contents [ text: "Send" ]`

- `fit_contents(vertical)` only changes the height
- `fit_contents(horizontal)` only changes the width

### max_width
The most of its parent's width a box can take, from 1% to 100%.

```adl
message: box, fit_contents, max_width(75%) [ text: {message} ]
```

- A box that's already smaller doesn't change

### scroll
Lets a list go past the edge of its parent. Only works on a `list`.

```adl
messages: list, scroll(vertical) [
    message: box [ text: {message} ],
]
```

- `scroll(vertical)` goes up and down
- `scroll(horizontal)` goes side to side

### align
Aligns a box to a side of its parent.

```adl
corners: layers [
    bottom_left: box, fit_contents, align(bottom, left) [
        text: "bottom left",
    ],
    top_right: box, fit_contents, align(top, right) [
        text: "top right",
    ],
]
```

- Takes `left`, `right`, `top`, and `bottom`
- A side that's left out is in the middle
- Does nothing if the box already fills its parent

## Symbols
| Symbol | What it does |
|---|---|
| `:` | comes after a name, or between the numbers in `aspect_ratio` |
| `,` | separates things |
| `[ ]` | what's inside a box, style, or group |
| `( )` | details for a word in the header |
| `/` | a folder |
| `.` | a file, a style in a file, or a token in a group |
| `$` | a token |
| `{ }` | an insert, filled in by the program |
| `#` | a color |
| `%` | how much of the parent, only in `max_width` |
| `" "` | words |
| `//` | a comment |
| `///` | a comment that shows when you hover over the name |
