# Quest appraisal Charm Sniper

Open Utility with F6 or Start + Left on the quest's unappraised-charms screen.
A compact sniper overlay replaces the main browser. The game retains controller
input, including its normal Appraise button. Mouse clicks select an upcoming
batch; there is no automatic confirmation or RNG/timer/inventory modification.
The normal Utility continues to capture game input on its other screens.

The current panel predicts the entire ordered charm batch if Appraise is pressed
on the next input update. The rolling list contains up to 15 future batches;
selecting a row pins its full results separately. Expired rows are replaced, but
a missed pinned target is never silently changed. More than eight charms can be
paged with the mouse. Forecasts beyond the native countdown, with a one-second
safety margin, are excluded. A short deadline gives fewer than 15 entries.

Timing cues use observed RNG speed and an adjustable 150 ms input lead. This is
an estimate, not a guarantee that a human press hits one exact game frame.
Background RNG consumption is tracked from the full 128-bit state. A skipped
state is shown as missed; an unrecognized sequence is shown as tracking lost.
An unsupported reward item (for example a weapon shard mixed into appraisal)
suppresses all batch predictions rather than displaying an incomplete batch.
Appraise remains usable when prediction is unavailable.

Melding is different: output is fixed when an order is confirmed and paid for.
Claiming completed orders does not reroll them. This overlay currently targets
quest appraisal; the local research CLI can inspect completed melding orders and
experiment with new-order forecasts, but it is not part of the shipped plugin.

## Verification

The predictor is tested against 192 native individual charm outputs across all
four charm types and both generation modes, and 128 native eight-charm appraisal
transactions (four Timeworn, then four Shining) including final RNG state.
Additional native runtime batch fixtures cover four complete transactions.
Two controlled native Appraise button transactions in a disposable Recomp instance at
30 and 60 FPS establish one RNG advance from the latest update snapshot before
generation. Native ARM instruction tests establish countdown rate at 30/60/120
FPS, displayed integer seconds, zero clamp and timeout branching. ARM integration
checks controller/mapper passthrough, mouse pinning, no mutation of native reward
or RNG data, unsupported-item suppression, and input drain after leaving.

All runtime validation uses a copied save in a headless, network-isolated game.
The user's running game is never controlled or patched. Research captures and
owned game binaries stay in ignored build directories, outside release archives.

The feature uses one additional 64 KiB loader page: the individual plugin budget
is now 9 MiB + 128 KiB. The current installed loader's primary-region layout
leaves room for that growth through HuntLog; other arbitrary mod combinations
still require checking their combined loader use. This feature was built and
tested without replacing the installed plugin or publishing a release.
