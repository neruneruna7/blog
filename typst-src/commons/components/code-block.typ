#let block-style = (
  "width: 100%",
  "max-width: 100%",
  "min-width: 0",
  "box-sizing: border-box",
  "margin: 2rem 0",
  "padding: 0.7rem 1rem",
  "overflow: hidden",
  "border: 1px solid color-mix(in oklab, var(--foreground) 18%, transparent)",
  "border-radius: 0.65rem",
  "background: color-mix(in oklab, var(--background) 88%, var(--primary) 12%)",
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

// 表示上の折り返しに罫線が付かないよう、原文の各行を囲む。
#let line-style = (
  "display: block",
  "min-height: 1.65em",
  "border-bottom: 1px solid color-mix(in oklab, var(--foreground) 14%, transparent)",
).join("; ")

#let code-blocks(body) = {
  show raw.where(block: true): code => context {
    if target() == "html" {
      let attrs = (style: code-style)
      if code.lang != none {
        attrs.insert("data-lang", code.lang)
      }
      let lines = code.lines.map(line => html.elem(
        "span",
        attrs: (class: "code-line", style: line-style),
        line.body,
      )).join()
      html.elem("pre", attrs: (style: block-style), html.elem("code", attrs: attrs, lines))
    } else {
      code
    }
  }
  body
}
