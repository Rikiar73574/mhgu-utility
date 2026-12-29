# Weapon-aware Set Builder priorities

The default recommendations follow Awesomeosity’s *Yet Another Weapon Guide* skill sections. These are ordinal preferences, not damage multipliers. Existing per-skill weights and Priority 1–4 assignments remain user overrides.

## Ranking and search

The highest user-ordered priority bucket leads automatic recommendations. At equal scores in that bucket, the existing honest weak-point raw/element objective breaks ties; remaining buckets and defense then distinguish builds. This can deliberately recommend a lower-EFR GS build with Focus over a higher-EFR build without it. It does not claim Focus adds flat raw or a guaranteed DPS percentage.

Candidate targets, alternative openings and jewel refinement use the same weapon-aware preferences. Required skills remain hard minimum requirements. The EFR and elemental arithmetic is unchanged. Conditional effects (draw attacks, Repeat Offender, Challenger, oils, phials and so on) are not silently included in generic EFR.

## Defaults

Weakness Exploit, Critical Boost and useful affinity are shared critical recommendations. Flat Attack is a lower-weight progression filler. The table highlights weapon-specific differences, rather than a fixed mandatory set.

| Weapon | Default recommendation differences | Guide |
|---|---|---|
| Great Sword | Focus in Priority 1; Critical Draw highly ranked; Punish Draw support; Quick Sheathe optional | [GS](https://docs.google.com/document/d/13kmspgyEueftjE7X5MgjU_sFPg_tAbI-XhG67j9_jzg/edit) |
| Long Sword | Critical core; sharpness support; Focus and Quick Sheathe optional | [LS](https://docs.google.com/document/d/1bKMFy1sYZqsLE5MamewDafHQeedfAUnu0_SudE6Vi0k/edit) |
| Sword and Shield | Critical core, matching element/status and Elemental Crit; sharpness support | [SnS](https://docs.google.com/document/d/1QDcxvxkucf-EnydfKHvYSVwI48H_psn9qnEuKJ_uRuw/edit) |
| Dual Blades | Razor Sharp in Priority 1; matching element preferred over general Element Up; Repeat Offender valuable | [DB](https://docs.google.com/document/d/1u0p9hI6YU7cxw5uqhdhQ6LxMO0LeBPHmmeudYVUMJWw/edit) |
| Hammer | Critical core; sharpness and earplugs optional; Focus and KO skills are not core | [Hammer](https://docs.google.com/document/d/11kfDCmSUw3f7JlW6WNl0gIEfizGojTCcVGS5PPXVpk0/edit) |
| Hunting Horn | Critical core; Handicraft support; Maestro and Razor Sharp optional | [HH](https://docs.google.com/document/d/1eG5dLgWW_QoRAu4DVLg3-PfcwQw1pjWeun6gqAvoaIU/edit) |
| Lance | Critical core and sharpness support; Guard remains optional | [Lance](https://docs.google.com/document/d/10bGpoQzimud9qYeehM7PL4_0jFqqMm3gxkxtdJHAhOg/edit) |
| Gunlance | Razor Sharp in Priority 1; critical core for pokes; Artillery support | [GL](https://docs.google.com/document/d/17Ak4nDZoUauGa0bFQvHbY3PZ1unZPtFmFNMvIRlL640/edit) |
| Switch Axe | Critical core and sharpness support; Focus optional | [SA](https://docs.google.com/document/d/1PLWG7GAC0jvFkUmsF_ouyU1SIyOGWe1yzD5bNhzZrnE/edit) |
| Charge Blade | Critical core and sharpness support; no assumed impact-phial or universal Artillery requirement | [CB](https://docs.google.com/document/d/1T75XOU8z5TsLWAgOrMlcF9IBLrp7mLWGfXap-sZkJro/edit) |
| Insect Glaive | Razor Sharp in Priority 1; Handicraft support and critical core | [IG](https://docs.google.com/document/d/1Zn05lBEvdFgzITzb6AyLxcebL60AAG6M1MaTCUjgFCs/edit) |
| Light Bowgun | Critical core; rapid-fire/internal/ammo support; no guessed shot type | [LBG](https://docs.google.com/document/d/1O_m-kAo8tf2l__tn5rNJPPc2HLIoN7qfMRL1PDZkdrY/edit) |
| Heavy Bowgun | Critical core; ammo support; Rapid Fire irrelevant; no guessed shot type | [HBG](https://docs.google.com/document/d/1KRWPRfa6KzmurKs0tbdTcOJNEBu36Y95ttPEW3xlztM/edit) |
| Bow | Critical core; Focus, TrueShot and Load Up support; ammo saving optional; no guessed arrow type | [Bow](https://docs.google.com/document/d/1vuDNCYYhNvSPHMqPwoC2cyjF-qcuXztYsipi9jUZHa0/edit) |

Matching ammo/arrow skills remain neutral until an actual ammo/arrow choice is available. The guides explicitly condition these recommendations on that choice. The current model also does not assume hunting style, phial damage share, song/oil uptime or monster enrage uptime.

## Sharpness status display

The build’s effective Handicraft selects its gauge. Display pixels are converted to units at 5 units/pixel, verified against native `kireajiData.kad` thresholds. The bar shows nonzero color lengths and conditional ordinary-contact counts. Hit counts assume a one-unit contact without bounce or special attack modifiers; Razor Sharp counts are averages, Blunt Edge doubles consumption, and Heavy Polish suppresses fixed hit-count claims. These display estimates do not change EFR.
