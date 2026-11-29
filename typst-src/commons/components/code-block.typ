#let block-style = (
  "width: 100%",
  "max-width: 100%",
  "min-width: 0",
  "box-sizing: border-box",
  "margin: 2rem 0",
  "padding: 0.7rem 1rem 0.7rem 0.4rem",
  "overflow: hidden",
  "border: 1px solid color-mix(in oklab, var(--foreground) 18%, transparent)",
  "border-left: 2px solid var(--foreground)",
  "border-radius: 0 0.65rem 0.65rem 0",
  "background: color-mix(in oklab, var(--background) 95%, var(--primary) 5%)",
  "color: var(--foreground)",
  "line-height: 1.65",
).join("; ")

#let code-style = (
  "display: block",
  "min-width: 0",
  "max-width: 100%",
  "overflow-wrap: anywhere",
  "white-space: pre-wrap",
  "tab-size: 2",
  "font-family: var(--font-code)",
  "font-variant-ligatures: none",
  "font-size: 0.88em",
).join("; ")

// 最大の行番号に必要な桁数で、各行のコード開始位置を揃える。
#let line-style(digits) = (
  "display: grid",
  "grid-template-columns: calc(" + str(digits) + "ch + 0.4em + 1px) minmax(0, 1fr)",
  "min-height: 1.65em",
).join("; ")

// 行番号
#let line-number-style = (
  "text-align: center",
  "padding-inline: 0.2em",
  "font-variant-numeric: tabular-nums",
  "color: color-mix(in oklab, var(--foreground) 35%, transparent)",
  "border-right: 1px solid color-mix(in oklab, var(--foreground) 14%, transparent)",
  "user-select: none",
).join("; ")

// コード本文
#let line-body-style = (
  "min-width: 0",
  "padding-left: 0.8em",
  "border-bottom: 1px solid color-mix(in oklab, var(--foreground) 14%, transparent)",
  "white-space: pre-wrap",
  "overflow-wrap: anywhere",
).join("; ")

#let code-blocks(body) = {
  show raw.where(block: true): code => context {
    if target() == "html" {
      let attrs = (style: code-style)

      if code.lang != none {
        attrs.insert("data-lang", code.lang)
      }

      let row-style = line-style(calc.max(2, str(code.lines.len()).len()))
      let lines = code.lines.map(line => {
        let number = if line.number < 10 {
          "0" + str(line.number)
        } else {
          str(line.number)
        }

        html.elem(
          "span",
          attrs: (
            class: "code-line",
            style: row-style,
          ),
          html.elem(
            "span",
            attrs: (
              class: "code-line-number",
              style: line-number-style,
              "aria-hidden": "true",
            ),
            number,
          )
          +
          html.elem(
            "span",
            attrs: (
              class: "code-line-body",
              style: line-body-style,
            ),
            line.body,
          ),
        )
      }).join()

      html.elem(
        "pre",
        attrs: (style: block-style),
        html.elem("code", attrs: attrs, lines),
      )
    } else {
      code
    }
  }
  body
}
