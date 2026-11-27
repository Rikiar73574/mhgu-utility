# Live appraisal charm sniper

Approved behavior: opening Utility during a quest appraisal opens a compact overlay instead of the normal browser. Show the complete current predicted batch, browse upcoming batches, select one, and follow its live RNG distance and confirmation cue. Display the native reward countdown and exclude targets beyond the deadline with an input safety margin. Controller input, including native Appraise, remains available to the game. Mouse controls select targets without controller focus switching. Missed or invalidated targets are explicit; never silently change the selected outcome.

Prediction must be pure: no writes to game RNG, timer, inventory, saves, or appraisal results; no automated confirmation. Read ordered unappraised item IDs from the reward list. Reject unknown items or invalid pointers instead of presenting a partial batch as complete. Use the verified native charm probabilities, including negative appraisal secondary skills and actual slot thresholds. Track targets by full 128-bit pre-generation state, not elapsed wall time. Estimates in seconds are secondary to exact RNG distance.

Validate timer semantics, active appraisal state, confirmation-to-generation RNG offset and complete eight-charm order in an isolated process. Existing live capture contains a verified four-Timeworn/four-Shining list and countdown observations; it is not itself proof of the actual clicked batch. Investigate mixed invalid early-reader rows before using capture aggregates. A passive overlay cannot guarantee a human one-frame input, so timing status must not imply otherwise.

Build and test in a feature branch and disposable game profile. Do not install into or control the user's running game, or publish a release as part of this request.
