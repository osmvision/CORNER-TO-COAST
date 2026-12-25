# World atlas sources

Built by `tools/atlas/build_atlas.py`. Do not edit these files by hand; rebuild them.

| File | Source | Licence and credit |
| --- | --- | --- |
| `countries.json` | Natural Earth 1:50m Admin 0 – Countries | Public domain. Credit is welcome: "Made with Natural Earth." |
| `rivers.json` | Natural Earth 1:50m Rivers + lake centerlines (scale rank 5 and below, lake centerlines dropped, simplified) | Public domain. |
| `us-relief.webp` | Copernicus DEM GLO-90, the same cached tiles, drawn in the American board's projection (Albers USA, as us-atlas) at the turf canvas's size: red = hillshade, green = elevation | Same credit as `relief.webp`, shown in the game. |
| `relief.webp` | Copernicus DEM GLO-90 (AWS open data bucket `copernicus-dem-90m`), smallest overview of each 1° tile, averaged to 2048×1024 | Free licence with required credit, shown in the game's world view: "© DLR e.V. 2010-2014 and © Airbus Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European Union and ESA; all rights reserved." |

`relief.webp` is checked in (2048×1024, every land tile read: 26,475 tiles). The world view still works without it, as a flat sheet.
