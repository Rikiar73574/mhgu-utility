# Runtime content and third-party notices

The root MIT license applies to authored Compendium code. It does not relicense
third-party content or transfer ownership of Monster Hunter assets. Monster
Hunter game graphics, artwork and game text belong to CAPCOM.

The NRO contains generated item/weapon/gathering metadata, community icons,
scenic illustrations, weapon renders and locally converted game minimaps.
These are embedded in the plugin; this archive does not include separate raw
artwork, game tables, an NSO, saves or the local generation inputs.

- Community database facts and icon assets originate from Gathering Hall Studios'
  [MHGenDatabase](https://github.com/gatheringhallstudios/MHGenDatabase).
  Its supplied MIT notice credits DavianCorp (2014), retained in
  `licenses/MHGenDatabase-MIT.txt`. This is not a claim that CAPCOM ownership of
  game-derived content transfers under that notice.
- Weapon topology and selected item-source facts originate from
  [Kiranico MHGU](https://mhgu.kiranico.com/). Original weapon-render source URLs
  are retained in `licenses/weapon-art-sources.json`.
- Scenic illustration source pages/URLs and their original attribution are in
  `licenses/location-art-sources.json` and `licenses/location-art-provenance.txt`.
  Original minimap provenance is in `licenses/location-maps-provenance.txt`.
  No separate redistribution grant for those game graphics is asserted.
- Numerical skill explanations are independently authored from reviewed mechanics
  and native compound-skill identities. Reference links and explicit uncertainty
  notes are retained in `tools/skill_effects.py` in the source repository.
- Noto Sans JP/KR fallback fonts: SIL Open Font License 1.1,
  `licenses/Noto-OFL.txt`. Sources and conversion details are in
  `assets/fonts/README.md` in the source repository.
- Forge-RS code/linker support: MIT, Fexty (2026),
  `licenses/Forge-RS-MIT.txt`.
- Generic wishlist storage adapted from HuntLog: MIT, sadgnk169 (2026),
  `licenses/HuntLog-MIT.txt`.
- MHGURecomp build helpers: MIT, Rokk (2026),
  `licenses/MHGURecomp-MIT.txt`.

Source, local-input generation instructions and validation are available at
https://github.com/Rikiar73574/mhgu-utility .


Charm Sniper's charm probability tables are adapted from the MIT-licensed
jasmithc/mhgu-rng (translated from apmnnn/mhxx-rng), verified against native MHGU
1.4 generation. The original copyright and permission notice is retained in
`licenses/mhgu-rng-MIT.txt`. No saves or owned game data are included.

- Utility text uses an Open Sans subset, Copyright 2020 The Open Sans Project Authors, under SIL Open Font License 1.1. See `licenses/OpenSans-OFL.txt`.
- Utility and Set Builder header titles use a subset of Noto Serif Display Medium, Copyright 2022 The Noto Project Authors (https://github.com/notofonts/latin-greek-cyrillic), under SIL Open Font License 1.1. Source: `/usr/share/fonts/noto/NotoSerifDisplay-Medium.ttf`; the subset retains the original font copyright/license metadata and only the title glyphs. See `licenses/NotoSerifDisplay-OFL.txt`.
