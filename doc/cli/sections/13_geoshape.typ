#import "../lib.typ": infoblock

#pagebreak()

=== The `geoshape` parameter

The `--geometry` parameter sets the "shape" of the exported points. E.g. `--geometry line-all`. Different geographical representations can be generated, including poly-lines.

*Possible values:*

#table(
  columns: 3,
  align: horizon,
  table.header(
    [*Value*], [*Geometry*], [*Description*],
  ),
  `point-all`, "point", "All logged points exported (default if no option passed)",
  `point-multi`, "point", "Exported points correspond to marked/annotated events only",
  `point-single`, "point", "A point for each annotation. Same as `point-single-mid`",
  `point-single-mid`, "point", "A single point for each annotation. Uses the chronological mid-point, not an average.",
  `point-single-avg`, "point", "A single, averaged point for each annotation.",
  `line-all`, "poly-line", "Polyline from all logged points",
  `line-multi`, "poly-line", "Polyline, corresponds to marked/annotated events only",
  `circle-2d`, "polygon (circle)", "2D polygon, corresponds to marked/annotated events only",
  `circle-3d`, "polygon (circle)", "3D polygon, corresponds to marked/annotated events only",
)

`--downsample` can be used with all these options, but will be ignored for `point-single`, `circle-2d`/`circle-3d` since these will only ever result in a single point per annotation. `circle-2d` and `circle-3d` allow for further customisation, such as radius and height (`circle-3d`, KML-only). The circle options work in the same way as `point-single` and are currently only a visual flair, since radius and height are not yet derived from ELAN annotation values.

==== `point-all`
All points logged during the recording session will be exported. Any point that intersects with the time span of an annotation will inherit the annotation value as the coordinate description. Points that do not, will have no description.

```shell-unix-generic
geoelan eaf2geo ... --geometry point-all
```

```
ELAN-file

─────┼──────────┼──────────┼──────────┼──────>  ELAN time-line
 00:01:35   00:01:40   00:01:45   00:01:50
─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─
  │ Dayum │           │ Chcuh       │           Tier with annotations
  ├───────┤           ├─────────────┤           to geo-reference
  │       │           │             │
                      .             .
                      .             .
KML/GeoJSON-file      .             .
                      .             .
  + + +         + + + .             .
  ┊     + + + +     ┊ +             + <──────── Logged
  ┊       ┊ ┊       ┊ ┊ +       + + ┊           point
  ┊       ┊ ┊       ┊ ┊   + + +     ┊
  └───┬───┘ └───┬───┘ └──────┬──────┘
      │         │            │
 Points logged  │            │
  within ELAN   │            └ Description for each point in segment:
  annotation    │              "Chcuh" (placename)
  time span     │
      │         └ No descriptions for this segment,
      │           since there is no corresponding annotation
      │
      └ Description for each point in segment: "Dayum" (placename)
```

==== `point-multi`

Only points that intersect with the time span of an annotation will be exported and will inherit the annotation text as the coordinate description. Points that have no corresponding annotation will be discarded. _Useful for including points corresponding to marked events only_.

```shell-unix-generic
geoelan eaf2geo ... --geometry point-multi
```

```

  + + +
  ┊     + +           +             + <──────── Logged
  ┊       ┊           ┊ +       + + ┊           point
  ┊       ┊           ┊   + + +     ┊
  ┊       ┊           ┊             ┊
  └───┬───┘           └──────┬──────┘
 Points logged               │
  within ELAN                │
  annotation                 └ Description for each point in segment:
  time span                    "Chcuh" (placename)
      │
      └ Description for each point in section:
        "Dayum" (placename)
```

==== `point-single`

Only points that intersect with the time span of an annotation will be considered for export. The difference to `point-multi` is that each annotation will only generate a single point. The default behaviour is to use the chronological mid-point in the cluster. The reason being that unless the logged path is twisting and turning weighted average may end up outside the path, which is usually not ideal. If you do wish to use an average of the points logged within the annotation's time span, specify `point-single-avg` instead. Note that a custom `--downsample` value will be ignored for `point-single` since it may affect the result negatively. `--downsample` also has little use here, since the number of points in the output will not be affected and will be quite low compared to the other options. _Useful for distilling marked events, such as place names, to a single point for each event_.

```shell-unix-generic
geoelan eaf2geo ... --geometry point-single
```

```

      +
      │
      │
  Average for               +
 points logged              │
  within ELAN               │
  annotation                └ Description for point:
  time span                   "Chcuh" (placename)
      │
      └ Description for point:
        "Dayum" (placename)

```

==== `line-all`

All points logged during the recording session will be exported, resulting in a continuous polyline. Segments that intersect with an annotation inherit the annotation value as a description, whereas those that do not will have no description.

```shell-unix-generic
geoelan eaf2geo ... --geometry line-all
```

```
ELAN-file

─────┼──────────┼──────────┼──────────┼──────>  ELAN time-line
 00:01:35   00:01:40   00:01:45   00:01:50
─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─
  │ walk down-hill  │        │ walk up-hill │   Tier with annotations
  ├─────────────────┤        ├──────────────┤   to geo-reference
  │                 │        │              │


KML/GeoJSON-file
  ____           ___
  ┊   \         /   \                           Continuous polyline:
  ┊    \_______/    ┊\           ____________   only line-segments with
  ┊                 ┊ \         /           ┊   corresponding annotations
  ┊                 ┊  \_______/            ┊   have a description
  ┊                 ┊        ┊              ┊
  └────────┬────────┘        └───────┬──────┘
           │                         │
   'walk down-hill'           'walk up-hill'    Descriptions for
                                                line-segments
```

==== `line-multi`

Only points that intersect with the time span of an annotation will be exported, resulting in a broken-up line segments. These inherit the annotation value as a description. _Useful for representing paths corresponding to marked events only_.

```shell-unix-generic
geoelan eaf2geo ... --geometry line-multi
```

```
ELAN-file

─────┼──────────┼──────────┼──────────┼──────>  ELAN time-line
 00:01:35   00:01:40   00:01:45   00:01:50
─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─ ─
  │ walk down-hill  │        │ walk up-hill │   Tier with annotations
  ├─────────────────┤        ├──────────────┤   to geo-reference
  │                 │        │              │


KML/GeoJSON-file
  ____           ___
  ┊   \         /   \                           Broken-up polyline:
  ┊    \_______/    ┊            ____________   line-segments with no
  ┊                 ┊           /           ┊   corresponding annotation
  ┊                 ┊        __/            ┊   are discarded.
  ┊                 ┊        ┊              ┊
  └────────┬────────┘        └───────┬──────┘
           │                         │
   'walk down-hill'           'walk up-hill'    Descriptions for
                                                line-segments
```

==== `circle-2d`, `circle-3d`

`circle-2d`, and `circle-3d` work almost exactly like `point-single` with the difference that a circle is generated around the calculated average point. It is mostly a visual flair and its shape can currently not be affect by annotation values. `circle-2d` is flat against the ground, whereas `circle-3d` can take a height value to become a cylindrical 3D shape. Note that `circle-3d` only applies to KML. If circle output is specified, three more options become available.

```shell-unix-generic
geoelan eaf2geo ... --geometry circle-2d
```

#table(
  columns: 3,
  align: horizon,
  table.header(
    [*Value*], [*Description*], [*Default*]
  ),
  `--height`, "Height relative to ground in meters (`circle-3d`)", "",
  `--radius`, "Radius in meters (`circle-2d`, `circle-3d`)", `2.0`,
  `--vertices`, "Roundness, valid range 3 - 255 (3 will literally be triangle)", `40`,
)

```shell-unix-generic
geoelan eaf2geo ... --geometry circle-2d --vertices 5
```

```shell-unix-generic
geoelan eaf2geo ... --geometry circle-3d --height 10
```
