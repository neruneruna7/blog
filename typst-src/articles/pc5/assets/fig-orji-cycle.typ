
#show heading: set text(lang: "ja", font: "Harano Aji Gothic")
#show outline: set text(lang: "ja", font: "Harano Aji Gothic")
#set text(lang: "ja", font: "Harano Aji Gothic")

#set page(
  width: 80mm,
  height: 56mm,
  margin: 10mm,
)


#import "@preview/cetz:0.5.3": canvas, draw

#let node(name, label, pos, w: 2.4, h: 1.0, fill: luma(240)) = {
  let (x, y) = pos
  let half-w = w / 2
  let half-h = h / 2

  draw.rect(
    (x - half-w, y - half-h),
    (x + half-w, y + half-h),
    name: name,
    radius: 0.12,
    fill: fill,
    stroke: 1pt,
  )

  // テキストをノード中央アンカーに結びつける
  draw.content(
    str(name) + ".center",
    anchor: "center",
    [#label],
  )
}

#align(center, canvas({
  import draw: *

  // 四隅にノードを配置
  node("observation", [観察], (0, 3), w: 2.4, h: 1.0)
  node("reaction",    [反応], (4, 3), w: 2.4, h: 1.0)
  node("judgment",    [判断], (4, 0), w: 2.4, h: 1.0)
  node("intervention",[介入], (0, 0), w: 2.4, h: 1.0)

  // 矢印スタイル
  set-style(
    stroke: 1pt,
    mark: (end: "stealth"),
  )

  // サイクル
  line("observation.east",  "reaction.west")
  line("reaction.south",    "judgment.north")
  line("judgment.west",     "intervention.east")
  line("intervention.north","observation.south")
}))