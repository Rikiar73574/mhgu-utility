# Quest appraisal Charm Sniper

Open Utility with F6 or Start + Left on the quest's unappraised-charms screen.
A compact sniper overlay replaces the main browser. The game retains controller
input, including its normal Appraise button. Mouse clicks select an upcoming
batch; there is no automatic confirmation or RNG/timer/inventory modification.
The normal Utility continues to capture game input on its other screens.

Configure targets in Utility → Charm Sniper while outside quests. Each tier has
editable defaults: enabled status, minimum points, minimum slots, and an optional
second skill. Both skills must occur on the same charm. Different enabled targets
are alternatives. Add custom targets, delete entries or restore one tier's presets.
Save applies the edit; Back cancels it. The previous preferences are backed up
before saving and recovered if the primary file cannot be parsed.

Luminous defaults include the stronger single-skill targets and two more flexible
options: Attack ≥4 with Expert ≥2, or Attack ≥4 with Guard ≥2, both with at least
two slots. All defaults are individually checked against joint native skill/slot
limits. Targets with impossible tier combinations cannot be saved.

The overlay contains only matching upcoming batches; it no longer shows a changing
next-frame panel. It identifies the desirable charm even when it is later in the
batch, pins the first match automatically, and allows selecting another match.
The full selected batch remains stable. The incremental scanner checks consecutive
RNG positions with bounded work per render. Up to 15 matches are listed, fewer if
the countdown does not allow more. It never pads the list with ordinary batches.
The native remaining time minus a one-second confirmation margin bounds the
forecast horizon and is rechecked as time and observed RNG speed change.

Preferences are loaded in town and cached; no target-file I/O runs from the timed
overlay. Controller input remains available to the game, including Appraise.

Timing cues use observed RNG speed and an configurable input lead (0 ms by default). This is
an estimate, not a guarantee that a human press hits one exact game frame.
Background RNG consumption is tracked from the full 128-bit state. When a selected state is missed, the nearest future match is selected automatically.
Unrecognized RNG sequences restart scanning; neither case keeps a stale selection.
Rustshards and Ancient Shards consume one RNG advance and are included in batch
ordering, so later charms stay predictable. Their weapon results are not shown.
Other unsupported reward items suppress predictions rather than showing an
incomplete batch.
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
tested in isolation; local installation requires a game restart. No release is
published by these checks.

The compact panel is anchored below the native appraisal controls and timer.
Full selected-batch details expand in place instead of covering Appraise.

Identical skill/point/slot outcomes are grouped into one expandable row, even
when they occur at different batch positions or source tiers. Each listed timing
retains its own full RNG state and complete batch. Click a charm to expand the
separate opportunities, then click a timing to select it. The mouse wheel scrolls
long expanded lists. Gaps are never presented as a continuous valid interval.

After native Appraise is accepted, a passive 15-second result banner compares the
actual generated charm records against the selected charm. It reports success
(including a matching charm elsewhere in the batch), or early/late in RNG advances
relative to the selected start state. Unknown state distance or unreadable results
are explicitly unverified. This does not measure physical button reaction time.
The result banner keeps native controller input available and can be dismissed.
Input lead is adjusted in town settings in 25 ms increments, from 0 to 500 ms,
and persists across launches. The timed native panel only displays this value.

The appraisal screen now reuses its native frame and message objects. The Appraise
row includes the native right-stick glyph; R3 (or F6 / Start+Left) toggles a compact
expansion. Two grouped outcomes appear per page, with a full-batch view and
mouse controls. The native timer moves below the expanded frame. Closing or
appraising restores the original geometry and text style. No prediction window
is drawn with ImGui; the short post-appraisal result notification remains separate.

Both native timer layouts move as complete groups: timer-only and timer plus
equipment/item-box capacity. Each group keeps its own original position for
restoration when closing or appraising.

Input lead now defaults to 0 ms. Adjust it in the town Charm Sniper settings using the mouse buttons or Left/Right on the Input lead row (25 ms steps, 0–500 ms); it persists with targets. Existing files without this setting use 0 ms. The timed native panel displays the value without adjustment buttons. Actual appraisal feedback keeps the signed RNG distance and shows approximate missed frames and milliseconds from observed RNG advances per second and render-frame duration. These are estimates, not measured input windows.

### Choosing a desired charm in the native appraisal menu

Open Charm Sniper with R3 (keyboard: F8 or F6). LB/RB chooses the previous/next distinct predicted charm and pins its nearest upcoming RNG start immediately; no Appraise/Confirm press is needed to select. The header shows the selected number and the chosen row is labelled SELECTED and highlighted in gold. Selection follows onto the appropriate list page.

L3 (keyboard: F10) toggles the full predicted batch. In that view, LB/RB pages through its charms; returning to upcoming charms keeps the selected target. Left/Right arrow keys or [ / ] are keyboard equivalents for LB/RB. Mouse selection remains available. Appraise remains manual, with native Confirm passed through to the game. Missed targets still advance automatically and early/late feedback remains unchanged. Appraisal remains manual.

### Automatic slowdown near the selected timing

Charm Sniper → Slowdown settings controls the toggle, cap (5–10 FPS), and window (500–10,000 ms of predicted wall-clock time at the slowed FPS). Defaults are enabled, 10 FPS, and 3,000 ms. These settings persist with the target rules; legacy files receive these defaults.

Pacing applies only while a supported appraisal is open with a selected nearby target. The trigger uses the predicted ETA at the slowed FPS. Each RNG target gets at most one window, bounded by the configured duration plus one paced frame, then at least two seconds at normal FPS. A changing or missed target cannot chain slowdowns without that interval. Changing to a distant target, closing the panel, appraising, missing the target, or leaving the scene removes the pacing. If the slowed target is estimated to exceed the remaining native timer, slowdown is skipped or stopped. The mod never edits the saved recomp FPS setting, RNG, rewards, or native timer.

The appraisal estimator uses actual system-clock elapsed time, including pacing sleeps, rather than ImGui's 100 ms-clamped DeltaTime. The native countdown remains authoritative; reducing frame rate does not make a future RNG state arrive sooner. Timing and early/late feedback remain estimates.

The isolated native appraisal fixture measured 10.00 FPS and 5.00 FPS with the recomp target still at 30.0; over each three-second sample the native timer decreased by 3.00 seconds. Closing and a manual eight-charm appraisal both restored 30.00 FPS. The second fixture was reinitialized with a fresh timer for its independent 5 FPS measurement; the timer was not frozen during measurement. Local evidence: ignored `build/charm-rng/slowdown-validation.json`. Focused ARM regressions additionally verify no RNG/timer writes, selected-target navigation, native Appraise passthrough, and no pacing after close or scene exit.

Utility controller legends now share Set Builder's native face/shoulder/stick artwork and the game's D-pad/direction/Start glyphs across every section. Keyboard mode retains text key labels. Charm Sniper target actions use inline glyphs; the native appraisal panel uses verified `PAD_L`, `PAD_R`, `ANALOG_LS`, and `ANALOG_RS` tags.

Prediction text now overrides the native menu's per-frame disabled-colour repaint while expanded, restoring normal native colouring on close. Base text is white; the selected choice and target item in the full batch are gold, and the Appraise cue is green. Two larger choices are shown per page, with both skills, slots, matching-start count and appraisal position. Full batch opens at the selected target's position.
