
# Archfetch

I didn't like how fastfetch didn't allow custom logos with custom colors, so I made my own.

This was made in a single day, don't expect it working anywhere.

As the name suggests, it's currently only works on Arch Linux (and possibly related distros, I haven't tried running it anywhere else yet).

This program needs a terminal that supports truecolor (24-bit color), or else the ANSI escape codes will generate very silly and broken looking logos.


## Usage

Run "cargo r -- colored-donut.txt" to check out the donut showcase inspired by the famous "donut.c" code.

Or build it using "cargo b --release", then browse the 'target/' directory to find the executable (almost always in target/release/fetch).

