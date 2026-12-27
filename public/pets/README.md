# Pet figure assets

These figures are derived from four open-source pet projects:

- **pollen-codex-pets** (`https://github.com/mattt/pollen-codex-pets`): `Microduck` and `Reachy Mini` spritesheet frames in `src/figures/pets/pollen/`. Code is Apache-2.0; Reachy Mini art is Apache-2.0; Microduck art is CC BY-NC-SA 4.0 (noncommercial) — see `LICENSE-pollen-codex-pets.txt`, `LICENSE-reachy-mini-art.txt`, and `LICENSE-microduck-art.txt`.
- **pixel-pet** (`https://github.com/luantaoliu/pixel-pet`, MIT): `src/species/cat.ts`, `cat-skins.ts`, `dog.ts`, and `src/render/pixel-composer.ts` rendered to transparent PNG frames in `src/figures/pets/pixelpet/` — see `LICENSE-pixel-pet.txt`.
- **pixelpets** (`https://github.com/JOhnsonKC201/pixelpets`, MIT): the orange tabby cat frames extracted from `assets/showcase.png` into `src/figures/pets/pixelpets/` — see `LICENSE-pixelpets.txt`.
- **clawd-pet** (`https://github.com/abderrahimghazali/clawd-pet`, MIT): selected animated SVGs copied into `src/figures/pets/clawd/` — see `LICENSE-clawd-pet.txt`.

Changes made: spritesheet cells cropped, background keyed to transparent, pixel frames rasterized with their eye overlays, Clawd SVG viewBoxes cropped to their poses, and assets renamed for use in `PixelMascot`.
