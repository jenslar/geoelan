#import "lib.typ": infoblock, VERSION, TODAY

#set page(
  paper: "a4",
  number-align: center,
  margin: (
    left: 3.5cm,
    rest: 3.5cm
  ),
)
#set text(
  // font: "IBM Plex Sans",
  font: "Inter",
  size: 9pt,
  lang: "en",
  // baseline: -2pt,
)
#show raw: set text(
  font: "Iosevka",
  size: 9pt,
)
#set quote(
  block: true,
)
#set heading(numbering: "1.")
#show link: underline

*GeoELAN #VERSION #TODAY*

#infoblock[
  This manual describes the command line version of GeoELAN
]

#outline()

#include "sections/01_intro.typ"
#include "sections/02_requirements.typ"
#include "sections/03_install.typ"
#include "sections/04_preparation.typ"
#include "sections/05_walkthrough_01.typ"
#include "sections/06_walkthrough_02.typ"
#include "sections/07_walkthrough_03.typ"
#include "sections/08_walkthrough_04.typ"
#include "sections/09_commands.typ"
#include "sections/10_cam2eaf.typ"
#include "sections/11_cam2geo.typ"
#include "sections/12_eaf2geo.typ"
#include "sections/13_geoshape.typ"
#include "sections/14_cdata.typ"
#include "sections/15_locate.typ"
#include "sections/16_inspect.typ"
#include "sections/17_inspect_data.typ"
#include "sections/18_plot.typ"
#include "sections/19_manual.typ"
#include "sections/20_appendix.typ"
#include "acknowledge.typ"
#include "references.typ"
#include "plan.typ"
