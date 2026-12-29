// The name column gets all remaining space, including the hidden sidebar.
let layout = { collapsed: false, widths: null }
const minimum = [222, 74, 58, 55, 94]
let columns = [],
  drag = null
function saveLayout() {
  window.ipc.postMessage(JSON.stringify({ op: 'layout', layout }))
}
function restoreLayout(saved) {
  layout = saved
  $('diff').hidden = layout.collapsed
  $('showDiff').hidden = !layout.collapsed
  layoutTable()
}
function toggleDiff() {
  restoreLayout({ ...layout, collapsed: !layout.collapsed })
  saveLayout()
}
function drawHeaders(labels) {
  const names = ['Name', 'Size', 'Share', 'Files']
  $('tableHead').innerHTML = labels
    .map((label, i) => {
      const grip =
        i === 4
          ? ''
          : '<i class="grip" data-col="' +
            i +
            '" tabindex="0" role="separator" aria-orientation="vertical" aria-label="Resize ' +
            names[i] +
            '" title="Drag to resize · Double-click to reset columns"></i>'
      return '<div class="heading">' + label + grip + '</div>'
    })
    .join('')
}
function layoutTable() {
  if (!data || !results.clientWidth) return
  const explorer = document.querySelector('.explorer')
  const head = $('tableHead')
  const date = window.innerWidth > 1080
  const count = date ? 5 : 4
  const style = getComputedStyle(head)
  const width =
    results.clientWidth - 2 * parseFloat(style.paddingLeft) - (count - 1) * parseFloat(style.columnGap)
  const defaults = window.innerWidth > 1220 ? [100, 164, 90, 133] : [82, 119, 67, 105]
  const rest = (layout.widths || defaults).slice(0, count - 1).map((w, i) => Math.max(minimum[i + 1], w))
  // Constrain oversized saved widths without discarding them when a window shrinks.
  let deficit = minimum[0] + rest.reduce((a, b) => a + b, 0) - width
  for (const i of [1, 3, 2, 0]) {
    if (i >= rest.length || deficit <= 0) continue
    const delta = Math.min(deficit, rest[i] - minimum[i + 1])
    rest[i] -= delta
    deficit -= delta
  }
  columns = [width - rest.reduce((a, b) => a + b, 0), ...rest]
  explorer.style.setProperty('--cols', 'minmax(0,1fr) ' + rest.map((n) => n + 'px').join(' '))
  explorer.classList.toggle('noDate', !date)
  explorer.classList.toggle('shortShare', rest[1] < 95)
  head.querySelectorAll('.grip').forEach((g, i) => g.setAttribute('aria-valuenow', Math.round(columns[i])))
  fitTree()
}
function resizeDivider(index, change, base) {
  const next = base.slice()
  // Take space from the nearest columns first. A single drag can grow
  // Name even after Size reaches its minimum width.
  const dir = change > 0 ? 1 : -1
  const grow = dir === 1 ? index : index + 1
  let left = Math.abs(Math.round(change))
  for (let k = grow + dir; k >= 0 && k < next.length && left; k += dir) {
    const by = Math.min(left, Math.max(0, next[k] - minimum[k]))
    next[k] -= by
    next[grow] += by
    left -= by
  }
  const dateWidth = layout.widths?.[3] || 105
  layout.widths = next.slice(1).map(Math.round)
  if (next.length === 4) layout.widths.push(dateWidth)
  layoutTable()
}
const header = document.getElementById('tableHead')
header.addEventListener('pointerdown', (event) => {
  const grip = event.target.closest('.grip')
  if (!grip || event.button !== 0) return
  event.preventDefault()
  grip.focus()
  grip.setPointerCapture(event.pointerId)
  drag = { index: +grip.dataset.col, start: event.clientX, base: columns.slice(), id: event.pointerId }
  document.body.classList.add('resizing')
})
header.addEventListener('pointermove', (event) => {
  if (drag && event.pointerId === drag.id) resizeDivider(drag.index, event.clientX - drag.start, drag.base)
})
header.addEventListener('lostpointercapture', () => {
  if (!drag) return
  drag = null
  document.body.classList.remove('resizing')
  saveLayout()
})
function resetWidths() {
  layout.widths = null
  layoutTable()
  saveLayout()
}
header.addEventListener('dblclick', (event) => {
  if (event.target.closest('.grip')) resetWidths()
})
header.addEventListener('keydown', (event) => {
  const g = event.target.closest('.grip')
  if (!g) return
  if (event.key === 'Home') resetWidths()
  if (event.key === 'ArrowLeft' || event.key === 'ArrowRight') {
    event.preventDefault()
    resizeDivider(+g.dataset.col, (event.key === 'ArrowRight' ? 1 : -1) * (event.shiftKey ? 32 : 8), columns)
    saveLayout()
  }
})
