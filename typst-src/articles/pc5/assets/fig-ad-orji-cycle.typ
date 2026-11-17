
#show heading: set text(lang: "ja", font: "Harano Aji Gothic")
#show outline: set text(lang: "ja", font: "Harano Aji Gothic")
#set text(lang: "ja", font: "Harano Aji Gothic")

#set page(
  width: 130mm,
  height: 110mm,
  margin: 5mm,
)

#import "@preview/cetz:0.5.3": canvas, draw

// 中心座標・幅・高さからノードを作成
#let node(
  name,
  label,
  pos,
  w: 2.5,
  h: 0.7,
  dashed: false,
) = {
  let (x, y) = pos

  let border = if dashed {
    (paint: black, thickness: 0.7pt, dash: "dashed")
  } else {
    0.7pt + black
  }

  draw.rect(
    (x - w / 2, y - h / 2),
    (x + w / 2, y + h / 2),
    name: name,
    stroke: border,
    fill: white,
  )

  draw.content(
    name + ".center",
    label,
    anchor: "center",
  )
}

// ノード下部に説明文を配置
#let description(name, label) = {
  draw.content(
    name + ".south",
    box(fill: white, inset: 2pt)[#label],
    anchor: "north",
    padding: 0.08,
  )
}

#figure(
  align(center, canvas({
    import draw: *

    let solid = 0.8pt + black
    let dotted = (
      paint: black,
      thickness: 0.8pt,
      dash: "dashed",
    )
    let tip = (
      end: "stealth",
      stroke: (dash: none),
    )

    // ===== タイトル・外部の出来事 =====
    node(
      "title", [ORJI サイクル],
      (7.2, 9.1), w: 2.8,
    )

    node(
      "event", [外部の出来事],
      (7.2, 8.0), w: 2.8,
    )

    // ===== 期待・予測 =====
    node(
      "expectation",
      [期待・予測に基づく判断],
      (2.7, 6.4),
      w: 4.5,
      dashed: true,
    )

    // ===== ORJIの4要素 =====
    node(
      "observation", [観　察],
      (2.7, 4.55),
    )

    node(
      "reaction", [反　応],
      (10.5, 4.55),
    )

    node(
      "judgment", [判　断],
      (10.5, 2.15),
    )

    node(
      "intervention", [衝動・介入],
      (2.7, 2.15),
    )

    node(
      "new-event", [新たな外部の出来事],
      (7.1, 0),
      w: 3.7,
    )

    // ===== 通常のプロセス（実線） =====

    // 外部の出来事 → 観察
    line(
      "event.south-west",
      "observation.north-east",
      stroke: solid,
      mark: tip,
    )

    // 観察 → 反応
    line(
      "observation.east",
      "reaction.west",
      stroke: solid,
      mark: tip,
    )

    // 反応 → 判断
    line(
      "reaction.south",
      "judgment.north",
      stroke: solid,
      mark: tip,
    )

    // 判断 → 介入
    line(
      "judgment.west",
      "intervention.east",
      stroke: solid,
      mark: tip,
    )

    // 介入 → 新たな外部の出来事
    line(
      "intervention.south-east",
      "new-event.north-west",
      stroke: solid,
      mark: tip,
    )

    // ===== 罠（破線） =====

    // ① 期待・予測 → 観察
    line(
      "expectation.south",
      "observation.north",
      stroke: dotted,
      mark: tip,
    )
    content((2.15, 5.55), [①])

    // ② 期待・予測 → 反応
    line(
      "expectation.east",
      "reaction.north-west",
      stroke: dotted,
      mark: tip,
    )
    content((7.3, 5.85), [②])

    // ③ 観察 → 判断
    line(
      "observation.south-east",
      "judgment.north-west",
      stroke: dotted,
      mark: tip,
    )
    content((7.0, 3.55), [③])

    // ④ 観察 → 介入
    line(
      "observation.south",
      "intervention.north",
      stroke: dotted,
      mark: tip,
    )
    content((3.25, 3.35), [④])

    // ===== 各プロセスの説明 =====
    description(
      "observation",
      [（感覚・知覚・描写）],
    )
    description(
      "reaction",
      [（感情・情緒的反応）],
    )
    description(
      "judgment",
      [（認知・分析・評価）],
    )
    description(
      "intervention",
      [（意志・決断・行動）],
    )
  })),
)
