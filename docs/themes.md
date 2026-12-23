# Desktop themes

Open the **Settings** gear. The default is **System** with **Neutral**, which follows your desktop in grayscale. Choose Light or Dark to override it. The two dots beside each palette show its light and dark accents. Paper, Graphite, Green glow and Amber are still available. In Neutral, the bulb warms briefly to gold on a roll and throws off small sparks after Keep. Reduce motion suppresses both effects. The terminal uses your terminal palette.

Three optional themes draw on Sanzo Wada's [1933 to 1934 color studies](https://en.seigensha.com/books/978-4-86152-772-2/). We used [digital approximations of the pairs](https://colors.xiaoxiaodong.ai/en/world/wada) and adjusted surrounding surfaces for legibility. The printed colors vary by edition and medium.

| Theme | Pair | Light accent | Dark accent |
| --- | --- | --- | --- |
| Indigo & Grenadine | 6 | `#051230` | `#F48067` |
| Madder & Fawn | 18 | `#4E1D4C` | `#D1B0A7` |
| Violet & Ocher | 42 | `#4F4086` | `#E2B540` |

![The dark Indigo and Grenadine palette in Discover](screenshots/indigo.png)

For a retro terminal, choose **Green glow** or **Amber** in dark mode. Monospaced letters have a soft halo, with fine scanlines and a gentle falloff near the edges of the glass. The effect is static. Both palettes return to clean type in light mode.

![Night Courier in Green glow](screenshots/phosphor.png)

![Night Courier in Amber](screenshots/amber.png)

Try a [paired local palette](../themes/carmine.json) from a repository checkout.

```sh
IDEATE_PALETTE="$PWD/themes/carmine.json" ideate-desktop
```

```powershell
$env:IDEATE_PALETTE = (Resolve-Path ./themes/carmine.json).Path
ideate-desktop
```

Choose Local palette if a saved selection is active. Both arrays contain canvas, card, ink and accent in that order. Use six-digit hexadecimal RGB strings with a leading hash. Each text color must contrast at least 4.5 to 1 against both backgrounds. The loader accepts up to 4 KiB of JSON, with no executable hooks or remote assets. The palette is inspired by [Omarchy](https://learn.omacom.io/2/the-omarchy-manual/92/making-your-own-theme). Omarchy theme directories require conversion.

Appearance settings live alongside Collection in `appearance.json`. A custom palette still needs the file path at launch. Test both modes, focus, hover, selected rows, small windows and text scaling before sharing a theme.
