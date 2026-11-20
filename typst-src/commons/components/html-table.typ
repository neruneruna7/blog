// HTML では意味的な <table> を構成し、PDF 等では標準 table に委譲する。
// Typst 0.15 系 API を基準とする。

#let _css-length(v) = if v == auto { "auto" } else if type(v) == relative {
  "calc(" + repr(v) + ")"
} else { repr(v) }

#let _css-color(v) = {
  assert(type(v) == color, message: "HTML の my-table は単色のみサポートする（gradient/tiling は未対応）")
  v.to-hex()
}

#let _css-stroke(v) = {
  if v == none { return "none" }
  let thickness = 1pt
  let paint = black
  let kind = "solid"
  if type(v) == length {
    thickness = v
  } else if type(v) == color {
    paint = v
  } else if type(v) == stroke {
    thickness = if v.thickness == auto { 1pt } else { v.thickness }
    paint = if v.paint == auto { black } else { v.paint }
    if v.dash == "dashed" { kind = "dashed" }
    if v.dash == "dotted" { kind = "dotted" }
  } else if type(v) == dictionary {
    thickness = v.at("thickness", default: 1pt)
    paint = v.at("paint", default: black)
    let dash = v.at("dash", default: "solid")
    if dash == "dashed" or dash == "dotted" { kind = dash }
  } else {
    panic("HTML の my-table: 未対応の stroke 値 " + repr(v))
  }
  assert(type(paint) == color, message: "HTML の my-table は単色罫線のみサポートする")
  _css-length(thickness) + " " + kind + " " + _css-color(paint)
}

#let _pick(value, x, y) = {
  if type(value) == function { value(x, y) }
  else if type(value) == array {
    assert(value.len() > 0, message: "スタイル配列を空にできない")
    value.at(calc.rem(x, value.len()))
  } else { value }
}

#let _edge(s, dir) = {
  if type(s) != dictionary { return s }
  let xy = if dir == "top" or dir == "bottom" { "y" } else { "x" }
  s.at(dir, default: s.at(xy, default: none))
}

#let _padding(v) = {
  if type(v) != dictionary {
    let p = _css-length(v)
    return "padding: " + p + ";"
  }
  let vertical = v.at("y", default: 0pt)
  let horizontal = v.at("x", default: 0pt)
  let sides = (
    _css-length(v.at("top", default: vertical)),
    _css-length(v.at("right", default: horizontal)),
    _css-length(v.at("bottom", default: vertical)),
    _css-length(v.at("left", default: horizontal)),
  )
  "padding: " + sides.join(" ") + ";"
}

#let _alignment(a) = {
  if a == auto or a == none { return "" }
  let x = a.x
  let y = a.y
  let result = ""
  if x != none {
    result += "text-align: " + (
      if x == center { "center" }
      else if x == right { "right" }
      else if x == end { "end" }
      else if x == start { "start" }
      else { "left" }
    ) + ";"
  }
  if y != none {
    result += "vertical-align: " + (
      if y == horizon { "middle" }
      else if y == bottom { "bottom" }
      else { "top" }
    ) + ";"
  }
  result
}

#let _col-count(columns) = if columns == () { 1 } else if type(columns) == int {
  assert(columns > 0, message: "columns は正の整数でなければならない")
  columns
} else if type(columns) == array {
  assert(columns.len() > 0, message: "columns 配列は空にできない")
  columns.len()
} else { 1 }

#let _column-widths(columns, n) = {
  if columns == () { return range(n).map(_ => "auto") }
  if type(columns) != array {
    let width = if type(columns) == relative or type(columns) == length { _css-length(columns) } else { "auto" }
    return range(n).map(_ => width)
  }
  // HTML table では fr が使えない。全列 fr の場合のみ比率を % へ変換する。
  let only-fr = columns.all(c => type(c) == fraction)
  if only-fr {
    let weights = columns.map(c => float(repr(c).replace("fr", "")))
    let total = weights.sum()
    assert(total > 0, message: "列幅の fr 合計は正でなければならない")
    return weights.map(w => str(w / total * 100) + "%")
  }
  columns.map(c => if type(c) == fraction or c == auto { "auto" } else { _css-length(c) })
}

#let _row-height(rows, y) = {
  if type(rows) == array and rows.len() > 0 {
    let v = rows.at(calc.rem(y, rows.len()))
    if v != auto and type(v) != fraction { return "height: " + _css-length(v) + ";" }
  } else if type(rows) == relative or type(rows) == length {
    return "height: " + _css-length(rows) + ";"
  }
  ""
}

#let _key(x, y) = str(x) + ":" + str(y)

// table.header/footer の内側の要素を取り出し、セルと線を平坦化。
#let _flatten(children) = {
  let result = ()
  for item in children {
    if type(item) == content and item.func() == table.header {
      for child in item.children { result.push((part: "head", value: child)) }
    } else if type(item) == content and item.func() == table.footer {
      for child in item.children { result.push((part: "foot", value: child)) }
    } else {
      result.push((part: "body", value: item))
    }
  }
  result
}

#let _layout(children, n) = {
  let entries = _flatten(children)
  let occupied = (:)
  let placed = ()
  let rules = ()
  let cx = 0
  let cy = 0
  let max-y = -1
  let previous-part = none

  for entry in entries {
    if previous-part != none and entry.part != previous-part {
      if cx > 0 { cy += 1; cx = 0 }
    }
    previous-part = entry.part
    let item = entry.value
    let is-content = type(item) == content
    let f = if is-content { item.func() } else { none }

    if f == table.hline or f == table.vline {
      let horizontal = f == table.hline
      let default-position = if horizontal { top } else { start }
      assert(item.at("position", default: default-position) == default-position,
        message: "HTML の my-table: hline/vline の非デフォルト position は未対応")
      let coord = item.at(if horizontal { "y" } else { "x" }, default: auto)
      if coord == auto {
        coord = if horizontal { cy + (if cx > 0 { 1 } else { 0 }) } else { cx }
      }
      let limit = if horizontal { n } else { 100000 }
      let last = item.at("end", default: none)
      if last == none { last = limit }
      rules.push((
        axis: if horizontal { "h" } else { "v" },
        pos: coord,
        start: item.at("start", default: 0),
        end: last,
        stroke: item.at("stroke", default: 1pt + black),
      ))
      continue
    }

    let wrapped = f == table.cell
    let cs = if wrapped { item.at("colspan", default: 1) } else { 1 }
    let rs = if wrapped { item.at("rowspan", default: 1) } else { 1 }
    assert(cs >= 1 and rs >= 1 and cs <= n, message: "セル結合範囲が不正")

    let x = if wrapped { item.at("x", default: auto) } else { auto }
    let y = if wrapped { item.at("y", default: auto) } else { auto }
    let is-auto = x == auto and y == auto
    if y == auto { y = cy }
    if x == auto { x = if is-auto { cx } else { 0 } }

    // 自動配置。rowspan で占有済みのスロットを飛ばす。
    let attempt = 0
    while is-auto and (
      x + cs > n or range(rs).any(dy => range(cs).any(dx => _key(x + dx, y + dy) in occupied))
    ) {
      x += 1
      if x + cs > n { x = 0; y += 1 }
      attempt += 1
      assert(attempt < 100000, message: "セルを自動配置できない")
    }
    assert(x >= 0 and y >= 0 and x + cs <= n, message: "table.cell の x / y / colspan が範囲外")
    for dy in range(rs) {
      for dx in range(cs) {
        assert(not (_key(x + dx, y + dy) in occupied), message: "table.cell の配置が重複している")
      }
    }

    let cell = (x: x, y: y, colspan: cs, rowspan: rs,
      body: if wrapped { item.body } else { item },
      element: if wrapped { item } else { none }, part: entry.part)
    placed.push(cell)
    for dy in range(rs) {
      for dx in range(cs) { occupied.insert(_key(x + dx, y + dy), cell) }
    }
    max-y = calc.max(max-y, y + rs - 1)
    cx = x + cs
    cy = y
  }
  (occupied: occupied, placed: placed, rules: rules, max-y: max-y)
}

#let _cell-style(cell, inset, align, fill, stroke, rules) = {
  let x = cell.x
  let y = cell.y
  let obj = cell.element
  let pad = _pick(inset, x, y)
  let alignment = _pick(align, x, y)
  let background = _pick(fill, x, y)
  let base = _pick(stroke, x, y)
  let override = if obj != none { obj.at("stroke", default: (:)) } else { (:) }

  if obj != none {
    let v = obj.at("inset", default: auto)
    if v != auto { pad = v }
    let v2 = obj.at("align", default: auto)
    if v2 != auto { alignment = v2 }
    let v3 = obj.at("fill", default: auto)
    if v3 != auto { background = v3 }
  }

  let sides = (:)
  for dir in ("top", "right", "bottom", "left") {
    let value = _edge(base, dir)
    if type(override) == dictionary {
      let axis = if dir == "top" or dir == "bottom" { "y" } else { "x" }
      value = override.at(dir, default: override.at(axis, default: value))
    } else { value = override }

    for rule in rules {
      if rule.axis == "h" {
        let covers = rule.start <= x and rule.end >= x + cell.colspan
        let intersects = rule.start < x + cell.colspan and rule.end > x
        if intersects and rule.pos > y and rule.pos < y + cell.rowspan {
          panic("HTML の my-table: 結合セル内部を横断する hline は未対応")
        }
        if rule.pos == y and dir == "top" and covers { value = rule.stroke }
        if rule.pos == y + cell.rowspan and dir == "bottom" and covers { value = rule.stroke }
        // 結合セルの一部だけを横断する線は CSS border で忠実に表現できない。
        if intersects and not covers and (rule.pos == y or rule.pos == y + cell.rowspan) {
          panic("HTML の my-table: 結合セルの一部にかかる hline は未対応")
        }
      } else {
        let covers = rule.start <= y and rule.end >= y + cell.rowspan
        let intersects = rule.start < y + cell.rowspan and rule.end > y
        if intersects and rule.pos > x and rule.pos < x + cell.colspan {
          panic("HTML の my-table: 結合セル内部を横断する vline は未対応")
        }
        if rule.pos == x and dir == "left" and covers { value = rule.stroke }
        if rule.pos == x + cell.colspan and dir == "right" and covers { value = rule.stroke }
        if intersects and not covers and (rule.pos == x or rule.pos == x + cell.colspan) {
          panic("HTML の my-table: 結合セルの一部にかかる vline は未対応")
        }
      }
    }
    sides.insert(dir, value)
  }

  let css = "box-sizing: border-box; font-weight: inherit; text-align: start; vertical-align: top; "
  css += _padding(pad) + _alignment(alignment)
  if background != none { css += "background: " + _css-color(background) + ";" }
  for dir in ("top", "right", "bottom", "left") {
    css += "border-" + dir + ": " + _css-stroke(sides.at(dir)) + ";"
  }
  css
}

#let _render-cell(cell, config) = {
  let attrs = (style: _cell-style(
    cell, config.inset, config.align, config.fill, config.stroke, config.rules,
  ))
  if cell.colspan > 1 { attrs.insert("colspan", str(cell.colspan)) }
  if cell.rowspan > 1 { attrs.insert("rowspan", str(cell.rowspan)) }
  let tag = if cell.part == "head" { "th" } else { "td" }
  html.elem(tag, attrs: attrs, cell.body)
}

#let _render-row(y, n, occupied, config) = {
  let result = []
  for x in range(n) {
    let cell = occupied.at(_key(x, y), default: none)
    if cell == none {
      // 未指定セルも枠線と余白を描画する。
      cell = (x: x, y: y, colspan: 1, rowspan: 1, body: [], element: none, part: "body")
      result += _render-cell(cell, config)
    } else if cell.x == x and cell.y == y {
      result += _render-cell(cell, config)
    }
  }
  html.elem("tr", attrs: (style: _row-height(config.rows, y)), result)
}

#let _render-group(group, n, occupied, config, at-start: false) = {
  let tag = if group.part == "head" and at-start { "thead" }
    else if group.part == "foot" { "tfoot" }
    else { "tbody" }
  let result = []
  for y in group.rows { result += _render-row(y, n, occupied, config) }
  html.elem(tag, result)
}

#let html-table(
  columns: (),
  rows: (),
  gutter: (),
  column-gutter: (),
  row-gutter: (),
  inset: 0% + 5pt,
  align: auto,
  fill: none,
  stroke: 1pt + black,
  ..cells,
) = context {
  if target() != "html" {
    table(
      columns: columns,
      rows: rows,
      gutter: gutter,
      column-gutter: column-gutter,
      row-gutter: row-gutter,
      inset: inset,
      align: align,
      fill: fill,
      stroke: stroke,
      ..cells,
    )
  } else {
    let n = _col-count(columns)
    let plan = _layout(cells.pos(), n)
    let config = (
      inset: inset, align: align, fill: fill,
      stroke: stroke, rows: rows, rules: plan.rules,
    )
    let gap-x = if column-gutter != () { column-gutter } else { gutter }
    let gap-y = if row-gutter != () { row-gutter } else { gutter }
    if gap-x == () or gap-x == auto { gap-x = 0pt }
    if gap-y == () or gap-y == auto { gap-y = 0pt }
    assert(type(gap-x) != array and type(gap-y) != array,
      message: "HTML の my-table で gutter 配列は未対応")
    let has-gap = gap-x != 0pt or gap-y != 0pt
    let style = "border-collapse: " + (if has-gap { "separate" } else { "collapse" }) + "; "
    style += "border-spacing: " + _css-length(gap-x) + " " + _css-length(gap-y) + "; "
    style += "table-layout: auto;"
    if type(columns) == array and columns.any(c => type(c) == fraction) {
      style += "width: 100%;"
    }

    let widths = _column-widths(columns, n)
    let cols = []
    for width in widths {
      cols += html.elem("col", attrs: (style: "width: " + width + ";"))
    }
    let groups = ()
    for y in range(plan.max-y + 1) {
      let row-part = "body"
      let seen-part = false
      for c in plan.placed {
        if c.y == y {
          if seen-part and c.part != row-part {
            panic("HTML の my-table: 同一行に header/footer/body を混在できない")
          }
          row-part = c.part
          seen-part = true
        }
      }
      if groups.len() == 0 or groups.last().part != row-part {
        groups.push((part: row-part, rows: (y,)))
      } else {
        let g = groups.pop()
        let rr = g.rows
        rr.push(y)
        g.rows = rr
        groups.push(g)
      }
    }

    let output = html.elem("colgroup", cols)
    for (index, group) in groups.enumerate() {
      assert(group.part != "foot" or index == groups.len() - 1,
        message: "table.footer の後に通常セルは置けない")
      output += _render-group(group, n, plan.occupied, config, at-start: index == 0)
    }
    html.elem("table", attrs: (class: "my-table", style: style), output)
  }
}
