# Desktop themes

Choose one appearance from the **Settings** gear. **System** follows the OS with neutral colors. **Light** and **Dark** fix the neutral appearance. A named theme replaces that selection. Paper and Madder & Fawn use light surfaces. Graphite, Indigo & Grenadine, Violet & Ocher, Green glow and Amber use dark surfaces. The three dots show the actual background, ink and accent. Choosing System again clears the named theme. The bulb warms briefly on a roll and celebrates a save unless motion is reduced.

While sorting raw ideas, use Tab to reach Settings and Enter to open it. Escape closes Settings and returns focus to the gear. K and D pause while a menu is open or a text field has focus. Release a held key and press it again to vote.

Three optional themes draw on Sanzo Wada's [1933 to 1934 color studies](https://en.seigensha.com/books/978-4-86152-772-2/). We used [digital approximations of the pairs](https://colors.xiaoxiaodong.ai/en/world/wada) and adjusted surrounding surfaces for legibility. The printed colors vary by edition and medium.

| Theme | Pair | Light accent | Dark accent |
| --- | --- | --- | --- |
| Indigo & Grenadine | 6 | `#051230` | `#F48067` |
| Madder & Fawn | 18 | `#4E1D4C` | `#D1B0A7` |
| Violet & Ocher | 42 | `#4F4086` | `#E2B540` |

![The dark Indigo and Grenadine palette in Discover](screenshots/indigo.png)

For a retro terminal, choose **Green glow** or **Amber** in dark mode. Monospaced letters have a soft halo, with fine scanlines and a gentle falloff near the edges of the glass. The effect is static. Switching to Light restores the neutral design.

![A card in Green glow](screenshots/phosphor.png)

![A card in Amber](screenshots/amber.png)

Try a [paired local palette](../themes/carmine.json) from a repository checkout.

```sh
IDEATE_PALETTE="$PWD/themes/carmine.json" ideate-desktop
```

```powershell
$env:IDEATE_PALETTE = (Resolve-Path ./themes/carmine.json).Path
ideate-desktop
```

Under **Local palette**, select System, Light or Dark. The top row restores neutral colors. Saving appearance stores a validated copy of the color values. The original path can then move or disappear. Both arrays contain canvas, card, ink and accent in that order. Use six-digit hexadecimal RGB strings with a leading hash. Each text color must contrast at least 4.5 to 1 against both backgrounds. The loader accepts up to 4 KiB of JSON, with no executable hooks or remote assets. The palette is inspired by [Omarchy](https://learn.omacom.io/2/the-omarchy-manual/92/making-your-own-theme). Omarchy theme directories require conversion.

Every built-in theme is tested for contrast in both modes: at least 4.5 to 1 for text, on the background, on cards and on buttons, and 3 to 1 for the ring that shows where the keyboard is. Another test changes the device from dark to light and back while the app is open. Both run on Windows, macOS and Linux.

Appearance settings live alongside Collection in `appearance.json`. Supply the path again to refresh a custom palette after editing its file. Test both modes, focus, hover, selected rows, small windows and text scaling before sharing a theme.
