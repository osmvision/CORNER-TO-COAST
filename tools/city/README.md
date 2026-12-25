# The pictures of the city

The fronts of the buildings are put together in Blender from an open kit, lit, and photographed
flat. The game wraps the pictures around plain boxes (`public/js/brick.js`), so a street of brick
houses costs a phone no more than a street of boxes.

Needed: Blender 4.5, Python with Pillow, and a work folder (`CITY_WORK`) laid out like this:

- `x/downtown/Exports/glTF (Godot)/`: the free Standard version of the Downtown City MegaKit (Quaternius, CC0)
- `x/kay/KayKit-City-Builder-Bits-1.0-main/`: City Builder Bits (KayKit, CC0)
- `dl/f/`: Limelight, Bebas Neue, Lobster and Alfa Slab One from Google Fonts (OFL)
- `fonts/`: Modak, Chango and Sedgwick Ave Display (OFL) and Yellowtail (Apache 2.0) from Google Fonts

```
export CITY_WORK=/path/to/work
for s in facades.py roofs.py props.py; do blender -b --factory-startup -P $s -- $PWD all; done
for s in facades.py roofs.py; do blender -b --factory-startup -P $s -- $PWD all dusk; done
python pack.py $CITY_WORK ../../public/city
```

The other cities and the blocks around the corners have a second sheet, made the same way:

```
blender -b --factory-startup -P fronts_town.py -- $PWD all
blender -b --factory-startup -P fronts_town.py -- $PWD all dusk
python pack_town.py $CITY_WORK ../../public/city
```

It writes `public/city/town-day.webp`, `town-dusk.webp` and `public/js/townkit.js`. Which front stands
in which city is written in `STYLES`, in `public/js/town.js`.

`pack.py` writes the sheets into `public/city` and `public/js/citykit.js`. To add a front, write a
function in `facades.py`, add its name to `names`, and use it from `places.js` or `corners.js`.
Neon and spray paint are drawn by `art.py`. What is only seen in the player's own streets, always in
the evening, is listed in `EVENING` and left black on the day sheet.
