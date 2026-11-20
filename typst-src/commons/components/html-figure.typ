// HTMLでも標準figureの番号付け・参照・キャプションを保つため、構造生成はTypstへ委譲する。
#let _css-length(value) = if type(value) == relative {
  "calc(" + repr(value) + ")"
} else {
  repr(value)
}

#let html-figure(
  body,
  alt: none,
  caption: none,
  kind: auto,
  supplement: auto,
  numbering: "1",
  gap: 0.65em,
  outlined: true,
) = figure(
    body + context {
      if caption != none and target() == "html" {
        // HTML出力では標準figureのgapが反映されないため、本文末尾に表示専用の間隔を置く。
        html.elem(
          "div",
          attrs: (
            class: "html-figure__caption-gap",
            "aria-hidden": "true",
            style: "display: block; height: " + _css-length(gap) + ";",
          ),
        )
      } else {
        []
      }
    },
    alt: alt,
    caption: caption,
    kind: kind,
    supplement: supplement,
    numbering: numbering,
    gap: gap,
    outlined: outlined,
  )
