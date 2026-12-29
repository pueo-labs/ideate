# A real build path for an improbable game

[Research index](../research.md) | [Legacy catalog](../../catalog/legacy.json)

Checked 2026-12-23. A user asking for a machine gets that machine. Modern styling on another platform cannot satisfy a C64 request. A vintage source format on a current machine is a separate route.

## Small, measurable budgets

| Target | Proposed boundary | What could falsify the route |
| --- | --- | --- |
| Commodore 64 | [cc65](https://cc65.github.io/doc/intro.html), text grid, integer state, no service. | Inspect the linked image and memory map. Finish a round in [VICE](https://vice-emu.sourceforge.io/vice_1.html) or on a C64, including keyboard and restart. |
| Amiga | [ACE](https://github.com/AmigaPorts/ACE) with [cross GCC](https://github.com/AmigaPorts/ACE/blob/main/docs/installing/ace.md), PAL 68000 OCS profile. A 320 by 256 four-plane buffer occupies 40,960 bytes before padding. | Two buffers alone require 81,920 bytes. Measure [chip RAM](https://amigadev.elowar.com/read/ADCD_2.1/Hardware_Manual_guide/node006A.html) including display lists, OS overhead and other assets. Disable accelerator features during tests. |
| Classic Mac | [Retro68](https://github.com/autc04/Retro68), Toolbox and QuickDraw. A Plus profile with a single monochrome window and mouse interaction. | Exercise window updates, file transfer and input on a real machine or [Mini vMac](https://www.gryphel.com/c/minivmac/index.html) with lawfully available system software. |
| Card-era source | [GNU Fortran fixed form](https://gcc.gnu.org/onlinedocs/gfortran/Fortran-Dialect-Options.html), 72 columns on a modern host. | Check truncation and fixed record input. This does not demonstrate physical card equipment or compatibility with a particular historical compiler. |

The engine restricts these routes to an explicit subset of small grid games. Tests exclude 3D engines, mandatory online services and modern GPU assumptions from that subset. A different machine or a new rule requires reviewing the budget again.

## The Floor Is Soup, C64 feasibility experiment

I compiled a minimal independent experiment with cl65 V2.19, Git 99b113d on Windows. A restaurant tilts and three units of soup approach the critic. Each bread basket absorbs one unit. In the right lane three times, the critic stays dry. Miss once and exactly one unit arrives. Both traces conserve mass.

The sim6502 target passed both traces. The C64 build produced a **3,834-byte PRG**. The simulator exercised the game logic, not Commodore hardware.

On 2026-12-25 the same program was played in [VICE 3.11](https://vice-emu.sourceforge.io/) with no source changes. It loads from a disk image, starts with RUN and reads the keyboard. Bread in row 3 three times ends with a dry critic. Starting in row 2 lets one unit through and ends with a wet one. The Plus/4 and PET builds gave the same two results. The C128 build runs on its 80-column display, which the screenshot tool could not capture, so its result is unknown. Nobody has tried it on a real machine.

![Two finished rounds on an emulated C64, one with a dry critic and one with a wet one](../screenshots/c64-soup.png)

This establishes a plausible build route for one mechanic only. The choice is deliberately trivial in this experiment. A worthwhile next test varies spill sources and lets the player preview competing routes.

### Reproduce the input and size checks

On 2026-12-28 the earlier program linked at 3,834 bytes again on Windows with cl65 V2.19, Git 99b113d. The example below now returns code 4 when input ends before the third valid row. Previously it would keep polling. With that change the C64 PRG measured **3,851 bytes** and the linker reported **103 bytes of BSS**. The fixture budgets are 4,096 bytes for the PRG and 128 bytes for BSS. These are regression limits for this experiment. They do not measure peak memory, the stack or available hardware RAM.

Run the first test with Cargo alone. The second needs cl65, sim65 and the C64 and sim6502 targets on the local machine.

```sh
cargo test --locked --test target_budget
cargo test --locked --test target_budget linked_soup -- --ignored --nocapture
```

The first test compares 12 supported and 11 impossible requests through the CLI and one MCP subprocess. It includes C64, Amiga, classic Mac, fixed-form Fortran on three modern hosts, modern Linux, mobile routes, PET, Plus/4 and a Go CLI for both Windows and Linux. It checks the full returned cards against each other and their routes against fixed expectations. For each match, the raw Markdown, a finished personal brief and the handoff must retain the target, requirements, limits, test and reference links. A matching route does not establish a working export.

The second test compiles the C block below and runs the two conservation checks. It also drives the interactive sim6502 build with invalid keys followed by every three-row sequence. An independent count of row 3 placements predicts all 375 running totals. Of 125 rounds, 64 caught nothing, 48 caught one unit, 12 caught two and one caught all three. Three incomplete streams returned code 4. The 200,000-cycle simulator cutoff catches a stuck loop. It is not a C64 frame budget. The updated C64 image was linked only. The VICE results above apply to the earlier version.

The following is the complete target-language experiment, separate from Ideate's Rust source. Save it as `soup.c` in a scratch directory.

```sh
cl65 -t sim6502 -DTEST -O -o soup.sim soup.c
sim65 soup.sim
cl65 -t c64 -O -m soup.map -o soup.prg soup.c
```

```c
#include <stdio.h>
#include <string.h>
static unsigned char soup[5][5], bread[5][5], caught;
static unsigned char turn;
static void reset(void) {
    memset(soup, 0, sizeof soup);
    memset(bread, 0, sizeof bread);
    soup[2][0] = 3;
    caught = turn = 0;
}
static unsigned char tilt(unsigned char lane) {
    unsigned char row, col, total;
    bread[lane][turn + 1] = 1;
    for (row = 0; row < 5; ++row) {
        for (col = 4; col > 0; --col) {
            soup[row][col] += soup[row][col - 1];
            soup[row][col - 1] = 0;
            if (bread[row][col] && soup[row][col]) {
                --soup[row][col];
                ++caught;
            }
        }
    }
    total = caught;
    for (row = 0; row < 5; ++row)
        for (col = 0; col < 5; ++col) total += soup[row][col];
    ++turn;
    return total == 3;
}
int main(void) {
    reset();
#ifdef TEST
    if (!tilt(2) || !tilt(2) || !tilt(2) || soup[2][3]) return 1;
    reset();
    if (!tilt(1) || !tilt(2) || !tilt(2) || soup[2][3] != 1) return 2;
    puts("PASS: dry and wet traces, volume conserved");
#else
    puts("THE FLOOR IS SOUP. CRITIC IN ROW 3.");
    while (turn < 3) {
        int key;
        puts("PLACE BREAD IN ROW 1-5 THEN RETURN");
        do {
            key = getchar();
            if (key == EOF) return 4;
        } while (key < '1' || key > '5');
        if (!tilt(key - '1')) return 3;
        printf("SOUP ABSORBED: %u OF 3\n", (unsigned)caught);
    }
    puts(soup[2][3] ? "WET CRITIC" : "DRY CRITIC");
#endif
    return 0;
}
```

## PET and Plus/4 link boundaries

On 2026-12-29 the same interactive source above linked with cl65 V2.19 (Git 99b113d) using the stock [PET](https://github.com/cc65/cc65/blob/99b113d/cfg/pet.cfg) and [Plus/4](https://github.com/cc65/cc65/blob/99b113d/cfg/plus4.cfg) linker configurations. Reproduce with `cargo test --offline --locked --test target_budget pet_and_plus4 -- --ignored --nocapture` after installing those targets.

| Target | PRG bytes including load address | Load address | Spare bytes under the 4,096-byte fixture cap |
| --- | ---: | --- | ---: |
| PET | 3,867 | 0x0401 | 229 |
| Plus/4 | 4,011 | 0x1001 | 85 |

Both images failed the other target's address check. Both padded copies failed at 4,097 bytes. A missing compiler produced no image. File size alone misses memory pressure, so a separate program reserves a 30,000-byte uninitialized array. With the stock 2 KiB stack reservation it linked for Plus/4 and overflowed PET RAM in BSS. These checks cover the default linker layouts only. The new images still need keyboard, display and restart checks on the machines.

## Equivalent checks for current devices

[Apple's submission requirements](https://developer.apple.com/support/upcoming-requirements/) list Xcode 26 or later and the iOS 26 SDK for current submissions. Since September 9, 2026, uploads must also target iOS 13 or later. Google Play has asked for [Android 16, API level 36](https://support.google.com/googleplay/android-developer/answer/11926878?hl=en) in new apps and updates since August 31, 2026. Both rechecked on 2026-12-25. Check the engine exporter, supported OS range, signing and real touch input. [Google Play policy](https://support.google.com/googleplay/android-developer/answer/16561298?hl=en) changes independently of Android runtime compatibility. Check [16 KB page sizes](https://developer.android.com/guide/practices/page-sizes) for all native libraries, including those packaged by an engine. Recheck these sources when building. The generator adds target checks offline and never promises store acceptance.


## Retro games selector

The [additional routes](../../catalog/retro.json) list inputs, constraints and a test for every machine. The first pass covers small turn-based boards. Modern Fortran is a separate language choice. The engine does not infer a homebrew build path from a current commercial console SDK.

- Consoles include NES, SNES, Genesis, Nintendo 64, Master System and PC Engine. See [cc65 NES](https://github.com/cc65/cc65/blob/master/doc/nes.sgml), [PVSnesLib](https://github.com/alekmaul/pvsneslib), [SGDK](https://github.com/Stephane-D/SGDK) and [libdragon](https://github.com/DragonMinded/libdragon).
- Handhelds include Game Boy, Game Boy Color, Game Boy Advance, Nintendo DS, Game Gear and Atari Lynx. See [GBDK targets](https://gbdk.org/docs/api/docs_supported_consoles.html), [GBA examples](https://github.com/devkitPro/gba-examples) and [DS examples](https://github.com/devkitPro/nds-examples).
- Computers include Amiga, C64, classic Macintosh, Apple II, Atari 800XL, C128, Plus/4, PET, ZX Spectrum, MSX and Amstrad CPC. Check [cc65](https://cc65.github.io/doc/intro.html) and [z88dk](https://github.com/z88dk/z88dk) for individual targets.

On December 23 we removed the success print from the TEST branch above and compiled with `cl65 -t TARGET -O -DTEST -m TARGET.map -o TARGET.rom soup.c`. Linked image sizes in bytes were NES 40,976, Apple II 1,092, Atari XL 3,491, C128 911, Plus/4 1,025, PET 910, Lynx 1,219 and PC Engine 8,192. sim6502 produced 857 bytes and sim65 returned zero on both traces together. The suffix is a scratch filename. Apart from the Plus/4 and PET builds played above, the binaries prove linking only.
