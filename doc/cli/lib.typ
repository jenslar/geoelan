// globals
#let VERSION = "v3.0.0"
#let TODAY = datetime.today().display()

// info block
#let infoblock(content) = {
  block(
    fill: luma(230),
    inset: 8pt,
    radius: 4pt,
    content,
  )
}
