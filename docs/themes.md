# Desktop themes

Choose **Appearance** to pair System, Light or Dark with Neutral, Paper, Graphite, Green glow or Amber. Reduce motion suppresses animation. A quiet one-color bulb responds briefly to a successful roll and a small burst marks Keep. The terminal uses your terminal palette.

Try a [paired local palette](../themes/sea-glass.json) from a repository checkout.

```sh
IDEATE_PALETTE="$PWD/themes/sea-glass.json" ideate-desktop
```

```powershell
$env:IDEATE_PALETTE = (Resolve-Path ./themes/sea-glass.json).Path
ideate-desktop
```

Choose Local palette if a saved selection is active. Both arrays contain canvas, card, ink and accent in that order. Use six-digit hexadecimal RGB strings with a leading hash. Each text color must contrast at least 4.5 to 1 against both backgrounds. The loader accepts up to 4 KiB of JSON, with no executable hooks or remote assets. The palette is inspired by [Omarchy](https://learn.omacom.io/2/the-omarchy-manual/92/making-your-own-theme). Omarchy theme directories require conversion.

Appearance settings live alongside Collection in `appearance.json`. A custom palette still needs the file path at launch. Test both modes, focus, hover, selected rows, small windows and text scaling before sharing a theme.
