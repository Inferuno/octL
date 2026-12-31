# ADL

ADL (anndy design language) is how octL apps say what they look like. ADLS is its style files.

```adl
hi_app [
    hi: box [
        text: "hi",
    ],
]
```

octL has to know what's inside an app to let you pull things out, and a normal app only hands it a finished picture. In ADL, everything is a box, so octL knows where each part is.

- **[Syntax](../documentation/adl/syntax.md)**
- **What it doesn't do:** ADL doesn't decide what happens when you click, and it doesn't save, load, or think. That's the program's job.
- **What it uses:** ADL itself uses nothing, but the `adl` CLI tool uses minifb to show the drawn screen.
