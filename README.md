# Fishtank in your terminal

![fishtank](docs/demo.gif)

## Install

**Homebrew** (macOS and Linux)

```sh
brew install gysahlgreene/tap/fishtank
```

**Download.** Get the archive for your machine from the
[latest release](https://github.com/gysahlgreene/fishtank/releases/latest), unpack it, and put
`fishtank` somewhere on your `PATH`. There are builds for Apple silicon and Intel Macs, and for
x86-64 and ARM Linux.

**Cargo** (needs Rust 1.85 or later)

```sh
cargo install fish-tank
```

## Use

```sh
fishtank
```

| Key | Does |
| --- | --- |
| `q` | quit |
| `w` | paint the water, or stop painting it |
| `s` | show the frame rate |

| Option | Does |
| --- | --- |
| `--water` | Also paint the water. By default only the sand and the creatures are painted, so a see-through terminal window stays see-through. |
| `--compat` | Draw edges with quarter-cell blocks, for terminals that show boxes instead of fish. |
| `--day` | Keep the lights on. After dark the tank dims, by your clock. |
| `--fps N` | Frames a second, 5 to 120. The default is 24. |

## What it needs

- **macOS or Linux.** Windows is not supported.
- **A terminal with 24-bit colour.**
- **Sextant block characters** (Unicode "Symbols for Legacy Computing"). Ghostty draws these itself,
  and so do several other modern terminals. If the fish have boxes round their edges, your
  terminal or font lacks them: use `--compat`.

## Thanks

To [asciiquarium](https://robobunny.com/projects/asciiquarium/html/) by Kirk Baucom, which this
set out to be a new take on, and to [ascii-reef](https://github.com/a0s/ascii-reef) by a0s for
showing how alive a simulated fish can look in text.

## Licence

MIT. See [LICENSE](LICENSE).
