// typst-src/common/blog-html/components/index.typ
//
// ブログ記事内で使用する再利用可能な部品を集約する．

// #import "article.typ": article
// #import "callout.typ": callout
#import "web-link-card.typ": web-link-card
#import "grid.typ": my-grid

#import "blog-rect.typ": blog-rect
#import "html-table.typ": html-table
#import "html-enum.typ": html-enum
#import "html-figure.typ": html-figure
#import "code-block.typ": code-blocks

// 全記事に適用する show ルールをまとめる．
#let global-show(body) = {
  show: code-blocks
  body
}
