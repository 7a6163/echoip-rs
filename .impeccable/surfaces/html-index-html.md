---
version: 1
slug: "html-index-html"
primary_target: "html/index.html"
related_targets: ["html/styles.html"]
---

# Surface brief: echoip lookup page (html/index.html)

Scope: the single HTML page every echoip deployment serves at `/` to browsers. Mode: Operate.
Audience: everyday visitors first (what is my IP, where does it say I am), developers/operators second (copyable curl commands, JSON shape).
Task: read the answer in one glance, look up another address, copy a command.
Constraints: no JavaScript, no external fonts or CDNs, OpenStreetMap iframe stays, dark mode via prefers-color-scheme, autoescape only (never `| safe`), every geo field may be absent, DB-IP attribution stays. User asked: less template-like, shorter page, better on phones; sections may be reorganised freely.

## Direction contract

THESIS: The lookup answer is issued as a boarding pass: the IP is the flight number, the location fields are the pass's labeled segments, and the plain-text endpoints are posted as a departures board beside it. Refuses the category default of a white hero card, a key/value table, and a blue button.

OWN-WORLD: Ink #0b0d10, slate #1c2127, steel #5c6269, panel ground #e6e8eb, white pass stock, one alert yellow #ffd400 reserved for change (a looked-up address, the `?ip=` part of every command). System monospace, uppercase and tracked for every label, tabular for every value; system sans only for prose. Pass: white stock, perforated stub edge, hairline-divided cells. Board: slate panel, fixed column rows, mono.

STORY: The visitor sees their address as a document they hold, knows instantly where it places them and who carries it, and can look up another address or copy the exact command for their terminal.

FIRST VIEWPORT: Ink top bar with echoip + host on the left and the lookup form on the right. Below, a two-column grid: left the pass (status chip, IP at display size in mono, country code as the destination, a cell grid of city/region/postal/time zone/ASN/organisation/decimal, a perforated stub with hostname, coordinates and codes) with the approximate-location map under it; right the slate departures board of `curl` commands and their live responses, spanning both rows. Phones stack pass, map, board.

FORM: Boarding pass + gate board (catalog challenger, chosen by the user over the assigned direction). Signature move: a looked-up address flips the pass status chip to alert yellow and lights the `?ip=` segment of every board command, held, like a changed gate; board rows flap in once on load. seed:8b7fde31ffa9be2c

FINISH: unreviewed and undocumented is unfinished; this build ends with the finish review, the verdict, DESIGN.md, and every shipping raster carrying its provenance
