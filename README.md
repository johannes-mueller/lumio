# A LED strip flower for the RP-Pico 2040

[![video of lumio](https://johannes-mueller.org/lumio.jpg)](https://johannes-mueller.org/lumio.mp4)

This is a bad weather afternoon hack during that I did in November 2023 to
decorate [our Esperanto assembly](https://events.ccc.de/congress/2023/hub/en/assembly/esperanto/)
at the [37c3](https://events.ccc.de/congress/2023/infos/startpage.html).  Since
many that came across asked for it, I've published the source code. It's now by no
means documented.  I'm not sure if I am going to change that.  :)

So just some basic stuff …


## What it is

We have 24 LED strips of 60 RGB LEDs each. Each strip glued to a L-profile
stick. The sticks are fixed with one end at the edge of a round disk the other
end points away from the disk usually like 60° upwards. So if you look at the
installation it looks like a funnel of LED strips. On these LED strips we can
show interesting light effects.


## Making of

I've chosen the RP-2040 for the project for two reasons.

* It has two SPIs. The plan was to have 24 LED strips with 60 LEDs each, so
  1440 LEDs in total. So each SPI handles 720 LEDs.

* The SPIs of the RP-2040 are said to deal with 5V quite well and as it turns
  out, I haven't experienced logic voltage issues – well maybe some small ones.

The LED strips are made of APA102 LEDs.  They work quite well with the SPI
busses of the RP-2040.  The APA102s are so-called 4-wire addressable LEDs.  Two
wires are for power supply and ground.  The third for the signal clock and the
fourth for the signal.  One crucial point that I've learned is that the signal
clock is not global, but each LED regenerates the clock signal, so that it does
not degenerate down the strip.  That's why there are two wires from the top of
each strip back to the bottom.

As it turns out the whole setup can take a quite some energy.  Letting all the
LEDs shine completly white would pull way more than 10 A. That's why quite some
thick cables (2.5 mm²) are used to feed the LED strips.  This is not sufficient
if all the LEDS are full white.  In practice we don't have those bright
programs.  The usual ones just take 3 A to 4 A.


## Programming

The whole thing is written in Rust. Basically, because I wanted to do something
with Embedded Rust.


## Repository layout

The project is a Cargo workspace:

| Crate            | Directory  | What it is                                                        |
| ---------------- | ---------- | ----------------------------------------------------------------- |
| `lumio-core`     | `core/`    | All show logic, LED model and player. `#![no_std]`, no hardware.  |
| `lumio-firmware` | `firmware/`| The RP2040 binary: hardware `Platform` + the show player.         |
| `lumio-sim`      | `sim/`     | WebAssembly simulator that renders the flower in a browser.       |

`lumio-core` talks to the outside world only through the `Platform` trait, so
the exact same show code runs on the microcontroller and in the browser.

The firmware is bare-metal code for the RP2040, so it can only be compiled for
a `none` target.  It is therefore not part of the workspace's default members:
a plain `cargo build` in the repository root builds `lumio-core` and
`lumio-sim` for the host, while the firmware is built explicitly.

Prerequisites (once):

```sh
cargo install flip-link elf2uf2-rs --locked
```

The Rust toolchain and compilation targets are pinned in
`rust-toolchain.toml`; `rustup` installs them automatically.

```sh
cargo build               # host build of lumio-core + lumio-sim
cargo test                # runs the simulator's unit tests
cargo firmware            # debug build for thumbv6m-none-eabi
cargo firmware-release    # release build
```

`cargo firmware` and `cargo firmware-release` are aliases defined in
`.cargo/config.toml`; they expand to
`cargo build -p lumio-firmware --target thumbv6m-none-eabi`.  Building the
firmware for the host fails on purpose with a hint to use these aliases.
Flashing via the configured runner:

```sh
cargo flash              # release build
cargo flash-debug        # debug build
```

Both expand to `cargo run -p lumio-firmware --target thumbv6m-none-eabi`;
`cargo flash` adds `--release`.


## Simulator

The simulator runs the real show code as WebAssembly and draws the 24×60 LEDs
as a star of beams on a `<canvas>`. It does not need a board. If a show panics,
the simulator stops and shows the panic message in a red banner; reload the page
to restart.

Prerequisites (once):

```sh
cargo install trunk --locked
```

The wasm target is installed through `rust-toolchain.toml`.

> **Note:** if `cargo install trunk` fails while compiling `libdeflate-sys`
> (`unknown argument no-evex512`), the local toolchain rejects that GCC target
> attribute. Install with
> `CFLAGS="-D__EVEX512__" CXXFLAGS="-D__EVEX512__" cargo install trunk --locked`.

Run it:

```sh
cd sim
trunk serve
```

Then open <http://127.0.0.1:8080>. Use the show picker to jump between effects,
pause/resume or step a single frame, change the speed, and press-and-hold the
**Advance** / **Action** buttons to imitate the two hardware buttons (a press
longer than 1 s is a long press). The panel shows how many frames the current
show has rendered, resetting whenever the show changes.

To build a static bundle instead of serving:

```sh
cd sim
trunk build --release   # output in sim/dist
```


Feel free to ask questions in the issue tracker.
