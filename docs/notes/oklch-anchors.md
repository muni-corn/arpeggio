# Oklch hue anchor calibration notes

## Background

Oklch hue angles differ significantly from HSV hue angles, and must be
measured rather than assumed. The old arpeggio code used HSV anchors (0°=red,
120°=green, 240°=blue) which are meaningless in Oklch.

## Empirical measurements

Measured via `palette::Oklch::from_color(srgb_color)` using palette 0.7:

| Color          | sRGB               | Oklch L | Oklch C | Oklch H |
| -------------- | ------------------ | ------- | ------- | ------- |
| Red (pure)     | (1.0, 0.0, 0.0)    | 0.628   | 0.258   | 29.2°   |
| Orange (pure)  | (1.0, 0.5, 0.0)    | 0.731   | 0.186   | 52.8°   |
| Yellow (pure)  | (1.0, 1.0, 0.0)    | 0.968   | 0.211   | 109.8°  |
| Olive          | (0.65, 0.63, 0.31) | 0.695   | 0.104   | 105.6°  |
| Green (pure)   | (0.0, 1.0, 0.0)    | 0.866   | 0.295   | 142.5°  |
| Aqua (pure)    | (0.0, 1.0, 1.0)    | 0.905   | 0.155   | 194.8°  |
| Blue (pure)    | (0.0, 0.0, 1.0)    | 0.452   | 0.313   | 264.1°  |
| Purple (vivid) | (0.5, 0.0, 1.0)    | 0.530   | 0.293   | 293.8°  |

Image-representative samples from `you_and_me.png`:

| Color            | Hex     | Oklch H | Notes                   |
| ---------------- | ------- | ------- | ----------------------- |
| Orange (#D26B15) | #D26B15 | 52.3°   | Warm orange, consistent |
| Yellow (#DC9C31) | #DC9C31 | 75.6°   | Yellow-orange region    |
| Green (#76893B)  | #76893B | 121.8°  | Olive green             |
| Aqua (#0FBDC0)   | #0FBDC0 | 196.5°  | Very stable near 195°   |
| Blue (#455799)   | #455799 | 270.4°  | Muted navy              |
| Purple (#A85495) | #A85495 | 337.2°  | More pink than purple   |

## Anchor decisions

- **Red (29°)**: consistent across saturation, well-separated from orange.
- **Orange (52°)**: pure orange is 52.8°; image samples cluster ~52°.
- **Yellow (105°)**: pure is 109.8° but olive yellows cluster at 95-106°;
  105° balances both. Wide half-width (±28°) to capture the full
  yellow-to-olive range.
- **Green (135°)**: pure is 142.5°, muted greens ~120-130°. Anchored at
  135° with wide half-width (±32°) to capture olive-to-vivid range.
- **Aqua (195°)**: very stable. Pure aqua 194.8°, image teal 196.5°.
- **Blue (265°)**: pure blue 264.1°, navy 270.4°. Tight cluster.
- **Purple (305°)**: pure vivid purple is 293.8° but image purples/magentas
  extend to 337°. Anchored at 305° with wide half-width (±40°) to cover
  the full purple-to-magenta range without encroaching on red (29°).
  The 276° gap between purple (305°) and red (29° = 389° in circular terms)
  is 84°, well beyond either half-width.

## Red/green swap prevention

The critical invariant: pure sRGB red (H=29.2°) must have a lower assignment
cost to the red slot (base08, anchor 29°) than to the green slot (base0B,
anchor 135°).

- Cost of red to red slot: `|29.2 - 29| / 18 = 0.011` → nearly zero.
- Cost of red to green slot: `|29.2 - 135| / 32 = 3.31` → capped at 1.0.

The green anchor is 106° away from red — far outside its half-width of 32°.
A red-hued cluster will always have cost ≈ 0 to the red slot and cost = 1.0
to the green slot, making red/green assignment confusion impossible.
