# Set Builder UI preview

Run `tools/native_preview/run.sh`, then open http://127.0.0.1:8780/.
`--save /path/to/system`, `--slot 0` and `--port 8780` select the source.
Restart the server to import a newly saved character.

This runs the production ARM UI and solver inside a small CPU interpreter. The
browser paints the mod's draw commands using its native font and icon artwork.
It does not launch MHGURecomp, Wine, a graphics device, or a full game instance.
The preview build uses its own target directory and never replaces an installed
or release plugin.

Read-only import includes all 2,000 equipment records, owned charms (including
signed secondary points), armor ownership, equipped weapon/level/socket count,
HR, gender, and saved Utility builds/settings. All preview changes are confined
to the new `build/ui-preview/profiles/<timestamp>/` folder.

Layout and skill evaluation use the mod's source. Native event/quest/forge
unlock calls are unavailable offline; the preview adapter returns unknown
rather than inventing unlocks. New search candidates are explicitly unverified,
while the standard HR/G armor boundary remains enforced. This is a UI and
save-data preview, not proof of identical in-game candidate availability or
GPU text rasterization. Click an active skill for its full description.

The 1.4 save layout is cross-checked against the upstream editor's
[Offsets.cs](https://github.com/Dawnshifter/MHXXSwitchSaveEditor/blob/master/MHXXSaveEditor/Data/Offsets.cs)
and [charm reader](https://github.com/Dawnshifter/MHXXSwitchSaveEditor/blob/master/MHXXSaveEditor/Forms/EditTalismanDialog.cs).
Only the reader is implemented here.

Build status shows a baseline raw EFR and a separate Weakness Exploit estimate
for physical hitzones of at least 45. It uses maximum sharpness (including
Handicraft), Attack, Critical Eye, Critical Boost, Bludgeoner and Bitter Affinity.
It excludes food/items/arts, element, motion values, hitzones, ammo-specific
multipliers and other conditional buffs. These values are not DPS or a hit
prediction. Compound/deviant bonuses are not expanded yet, so EFR is withheld
when such a skill is active rather than silently omitting its effects.
Village stars in the native mod come from reviewed quest-counter flags. An
offline save import without those flags displays `Village ?`, never a guessed
level. Wishlist feedback reports added/already-listed/owned counts and never
removes existing entries when adding missing pieces.
