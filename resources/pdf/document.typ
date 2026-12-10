// An invoice or a quote. Everything printed comes from /data.json, already translated and formatted.
#let data = json("/data.json")
#let l = data.labels
#let ink = rgb("#14112b")
#let grey = rgb("#6b6880")
#let line-color = rgb("#e4e2ec")
#let accent = rgb(data.color)

#set document(title: data.title, author: data.company.name)
#set page(
  paper: data.paper,
  margin: (x: 18mm, top: 18mm, bottom: 22mm),
  footer: context {
    set text(size: 7.5pt, fill: grey)
    data.company.name
    h(1fr)
    data.number + "  ·  " + counter(page).display("1/1", both: true)
  },
)
#set text(font: ("Noto Sans", "Noto Sans Arabic", "Noto Sans Bengali"), size: 9pt, fill: ink, lang: data.lang)
#set par(leading: 0.6em, spacing: 0.9em)

#let muted(body) = text(fill: grey, body)
#let caps(body) = text(size: 7pt, weight: "bold", fill: grey, tracking: 0.05em, upper(body))
#let stack-lines(items) = items.map(muted).join(linebreak())
// Amounts and numbers read left to right, also in Arabic, so a minus sign stays in front.
#let figure-text(body) = box(text(dir: ltr, body))

#block(width: 100%, fill: accent, height: 3pt)
#v(8mm)

#grid(
  columns: (1fr, auto),
  column-gutter: 12mm,
  align: (start + top, end + top),
  [
    #if data.logo != none {
      image(data.logo, height: 12mm)
    } else {
      text(size: 15pt, weight: "bold", fill: accent, data.company.name)
    }
    #v(7mm)
    #caps(data.heading) \
    #text(size: 20pt, weight: "bold", figure-text(data.number))
    #if data.stamp != none {
      h(4mm)
      box(
        inset: (x: 7pt, y: 3pt),
        radius: 3pt,
        stroke: 0.8pt + accent,
        baseline: -2pt,
        text(size: 8pt, weight: "bold", fill: accent, upper(data.stamp)),
      )
    }
    #if data.subject != none {
      v(1mm)
      text(size: 11pt, data.subject)
    }
  ],
  [
    #text(weight: "bold", data.company.name) \
    #stack-lines(data.company.lines)
  ],
)

#v(9mm)

#grid(
  columns: (1.4fr, 1fr, 1fr),
  column-gutter: 8mm,
  align: (start, start, end),
  [
    #caps(data.client.label) \
    #text(weight: "bold", data.client.name) \
    #stack-lines(data.client.lines)
  ],
  data.dates.map(date => [#caps(date.label) \ #figure-text(date.value)]).join(v(2mm)),
  [
    #caps(data.highlight.label) \
    #text(size: 16pt, weight: "bold", figure-text(data.highlight.value))
  ],
)

#v(9mm)

#table(
  columns: (1fr, auto, auto, auto),
  column-gutter: 6mm,
  inset: (x: 0pt, y: 6pt),
  align: (x, y) => if x == 0 { start } else { end },
  stroke: none,
  table.header(caps(l.description), caps(l.qty), caps(l.unit), caps(l.amount), table.hline(stroke: 0.8pt + ink.lighten(70%))),
  ..data
    .items
    .map(item => (
      [
        #item.description
        #if item.period != none [ \ #text(size: 7.5pt, fill: grey, item.period)]
      ],
      figure-text(item.quantity),
      figure-text(item.unit),
      text(weight: "medium", figure-text(item.amount)),
      table.hline(stroke: 0.5pt + line-color),
    ))
    .flatten(),
)

#v(4mm)

#let total-cells = ()
#for row in data.totals {
  let style = if row.kind == "total" {
    body => text(size: 10.5pt, weight: "bold", body)
  } else if row.kind == "muted" {
    body => text(size: 7.5pt, fill: grey, body)
  } else if row.kind == "paid" {
    body => text(fill: rgb("#047857"), body)
  } else {
    body => body
  }
  if row.kind == "total" {
    total-cells.push(grid.hline(stroke: 0.8pt + ink.lighten(70%)))
  }
  total-cells.push(style(if row.kind == "normal" { muted(row.label) } else { row.label }))
  total-cells.push(style(figure-text(row.amount)))
}

#align(end, block(width: 75mm, grid(
  columns: (1fr, auto),
  column-gutter: 6mm,
  inset: (y: 3.5pt),
  align: (start, end),
  ..total-cells,
)))

#if data.tax_note != none {
  v(5mm)
  muted(data.tax_note)
}

#if data.payments.len() > 0 {
  v(8mm)
  caps(l.transactions)
  v(1mm)
  table(
    columns: (1fr, auto, auto),
    column-gutter: 6mm,
    inset: (x: 0pt, y: 5pt),
    align: (x, y) => if x == 2 { end } else { start },
    stroke: none,
    ..data
      .payments
      .map(payment => (
        [#payment.gateway #h(2mm) #muted(payment.reference)],
        muted(figure-text(payment.date)),
        figure-text(payment.amount),
        table.hline(stroke: 0.5pt + line-color),
      ))
      .flatten(),
  )
}

#if data.notes != none {
  v(8mm)
  block(width: 100%, inset: (top: 4mm), stroke: (top: 0.5pt + line-color), muted(data.notes))
}

#if data.terms != none {
  v(6mm)
  caps(l.terms)
  v(1mm)
  muted(data.terms)
}

#if data.action != none {
  v(8mm)
  block(
    width: 100%,
    inset: 4mm,
    radius: 3pt,
    fill: accent.lighten(92%),
    [#text(weight: "bold", data.action.label) #h(2mm) #link(data.action.url, text(fill: accent, data.action.url))],
  )
}
