#import "../lib.typ": infoblock

#pagebreak()

== `manual`

#infoblock()[
  - *Command/alias:* `manual` / `m`
  - *Help:* `geoelan manual --help`
  - *Basic usage:* `geoelan manual --pdf`
]

`manual` exports or prints the contents of this file to screen, bute the full PDF-manual is also embedded within the compiled executable for convenience. Running `geoelan manual` with no flag prints the full manual to screen.

*Flags*

#table(
  columns: 2,
  align: horizon,
  table.header(
    [*Long*], [*Description*],
  ),
  "", [Print full plain text version to screen (no parameter required)],
  `--pdf`, [Save the full manual as a PDF to current directory],
)
