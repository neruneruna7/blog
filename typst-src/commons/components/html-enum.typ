// HTMLでは番号をリストマーカー任せにせず、Typstの番号文字を項目本文へ出力する。
#let _format-enum-number(pattern, number) = numbering(pattern, number)

#let _enum-entry(item, fallback-number) = {
  let is-enum-item = type(item) == content and item.func() == enum.item
  let explicit-number = if is-enum-item {
    item.at("number", default: auto)
  } else {
    auto
  }
  (
    number: if explicit-number == auto { fallback-number } else { explicit-number },
    body: if is-enum-item { item.body } else { item },
  )
}

#let html-enum(
  numbering: "1.",
  start: auto,
  reversed: false,
  ..items,
) = context {
  if target() == "html" {
    let children = items.pos()
    let next-number = if start == auto {
      if reversed { children.len() } else { 1 }
    } else {
      start
    }
    let rows = ()

    for item in children {
      let entry = _enum-entry(item, next-number)
      rows.push(
        html.elem("div", attrs: (role: "listitem"))[
          #_format-enum-number(numbering, entry.number)　#entry.body
        ],
      )
      next-number = entry.number + (if reversed { -1 } else { 1 })
    }

    html.elem("div", attrs: (role: "list"))[
      #for row in rows { row }
    ]
  } else {
    enum(
      ..items.pos(),
      numbering: numbering,
      start: start,
      reversed: reversed,
    )
  }
}
