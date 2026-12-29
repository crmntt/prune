const $ = (id) => document.getElementById(id)
const paths = {
  collapse: 'M3 4h18v16H3zM14 4v16m-7-11 3 3-3 3',
  bin: 'M3 6h18M9 6V3h6v3m-10 0 1 15h12l1-15M10 10v7m4-7v7',
  search: 'M20.5 20.5 16 16 M18 10.5a7.5 7.5 0 1 1-15 0 7.5 7.5 0 1 1 15 0',
  x: 'm6 6 12 12M6 18 18 6',
  plus: 'M12 5v14M5 12h14',
  minus: 'M5 12h14',
  folder: 'M2 7V5q0-2 2-2h6l2.5 3H20q2 0 2 2v10q0 2-2 2H4q-2 0-2-2Zm0 2h20',
  folderPlus: 'M2 7V5q0-2 2-2h6l2.5 3H20q2 0 2 2v10q0 2-2 2H4q-2 0-2-2ZM12 10v7M8.5 13.5h7',
  left: 'M20 12H4m7-7-7 7 7 7',
  right: 'M4 12h16m-7-7 7 7-7 7',
  up: 'M12 20V4m-7 7 7-7 7 7',
  down: 'M12 4v16m-7-7 7 7 7-7',
  more: 'm9 6 6 6-6 6',
  open: 'm6 9 6 6 6-6',
  refresh: 'M20 4v6h-6m6-1a8.5 8.5 0 1 0 .1 6',
  drive: 'M2 14 5 5h14l3 9v5H2zM2 14h20M6 16.5h.5M10 16.5h.5',
  diff: 'M10 4H5a2 2 0 0 0-2 2v12a2 2 0 0 0 2 2h5m4 0h5a2 2 0 0 0 2-2V6a2 2 0 0 0-2-2h-5M12 2v20M5.5 12h4m7-2v4m-2-2h4',
  filter: 'M3 7h6m4 0h8M3 17h10m4 0h4M9 4v6M15 14v6',
  check: 'm5 12 4 4 10-10',
  shield: 'M12 2 4 5v6c0 5 4 9 8 11 4-2 8-6 8-11V5zM8.5 12l2.5 2.5 5-5',
  eye: 'M2 12q10-16 20 0-10 16-20 0M15 12a3 3 0 1 1-6 0 3 3 0 1 1 6 0',
  copy: 'M9 9h12v12H9zM5 15H3V3h12v2',
  file: 'M5 2h9l5 5v15H5zM14 2v6h5',
  close: 'M12 2a10 10 0 1 0 0 20 10 10 0 1 0 0-20M8 12h8',
}
function icon(name, size = 17, stroke = 1.7) {
  return (
    '<svg width="' +
    size +
    '" height="' +
    size +
    '" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="' +
    stroke +
    '" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true"><path d="' +
    paths[name] +
    '"/></svg>'
  )
}
document
  .querySelectorAll('[data-icon]')
  .forEach(
    (el) =>
      (el.innerHTML = icon(
        el.dataset.icon,
        el.dataset.icon === 'diff' ? 21 : el.dataset.icon === 'shield' ? 15 : 18,
      )),
  )
const types = ['Videos', 'Archives', 'Images', 'Apps', 'Documents', 'Audio', 'Other']
const colors = ['#a8df85', '#a991ed', '#71b6ed', '#f0b568', '#ed8fa4', '#62cfc1', '#68717d']
function glyph(e, open) {
  if (e.dir)
    return (
      '<svg width="21" height="19" viewBox="0 0 24 21"><path fill="#ce933c" d="M1 5V3Q1 1 3 1h6l3 3h9q2 0 2 2v11q0 2-2 2H3q-2 0-2-2Z"/><path fill="#f8d99c" d="M3 6h18v11H3z"/><path fill="#f2bc60" d="' +
      (open ? 'M1 17 4 8h20l-3 10q0 1-2 1H3Z' : 'M1 7h22v10q0 2-2 2H3q-2 0-2-2Z') +
      '"/></svg>'
    )
  let detail = [
    'M9 10v8l6-4z',
    'M10 8h2v2h-2zm2 2h2v2h-2zm-2 2h2v2h-2zm0 3h4v3h-4z',
    'M6 17l4-6 3 4 2-2 3 4Z',
    'M8 10h8v7H8z',
    'M8 11h8v1H8zm0 3h8v1H8zm0 3h5v1H8z',
    'M11 10h5v2h-3v5h-4v-3h2z',
    'M8 12h8v1H8zm0 3h6v1H8z',
  ][e.category]
  return (
    '<svg width="21" height="20" viewBox="0 0 24 24"><path fill="' +
    colors[e.category] +
    '" d="M6 1h8l6 6v14q0 2-2 2H6q-2 0-2-2V3q0-2 2-2"/><path fill="#ffffff88" d="M14 1v6h6"/><path fill="#17161eaa" d="' +
    detail +
    '"/></svg>'
  )
}
function esc(s) {
  return String(s)
    .replaceAll('&', '&amp;')
    .replaceAll('<', '&lt;')
    .replaceAll('>', '&gt;')
    .replaceAll('"', '&quot;')
    .replaceAll("'", '&#39;')
}
function num(n) {
  return n.toLocaleString('en-US')
}
function countLabel(n, unit) {
  return num(n) + ' ' + unit + (n === 1 ? '' : 's')
}
function bytes(n) {
  let unit = 0
  while (n >= 1000 && unit < 5) {
    n /= 1000
    unit++
  }
  return (
    (unit ? n.toFixed(n >= 100 ? 1 : n >= 10 ? 1 : 2).replace(/\.?0+$/, '') : n) +
    ' ' +
    ['B', 'KB', 'MB', 'GB', 'TB', 'PB'][unit]
  )
}
const dateFmt = new Intl.DateTimeFormat('en-US', { month: 'short', day: 'numeric', year: 'numeric' })
const filters = { '': 'All items', files: 'Files only', folders: 'Folders only', large: 'Files ≥ 100 MB' }
const fresh = () => ({
  folder: 0,
  expanded: [],
  page: 0,
  diffPage: 0,
  review: false,
  query: '',
  filter: '',
  sort: 'size',
  asc: false,
})
let data,
  v = fresh(),
  past = [],
  future = [],
  timer,
  pending = null,
  scrollReset = false
function request(op = 'view', id) {
  if ((pending || !data) && op === 'view') return
  window.ipc.postMessage(JSON.stringify({ op, id, view: v }))
}
function navigate(folder, record = true) {
  if (record) {
    past.push({ ...v })
    future = []
  }
  v = { ...fresh(), folder, sort: v.sort, asc: v.asc }
  updateView()
}
function historyMove(src, dst) {
  if (!src.length) return
  dst.push({ ...v })
  v = src.pop()
  updateView()
}
function updateView() {
  clearTimeout(timer)
  $('query').value = v.query
  scrollReset = true
  request()
}
function locations(items) {
  const buttons = items
    .map(
      ([name, path], i) =>
        '<button data-action="scan" data-id="' +
        i +
        '" title="' +
        esc(path) +
        '">' +
        icon(path.length === 3 ? 'drive' : 'folder', 19) +
        esc(name) +
        icon('more', 15) +
        '</button>',
    )
    .join('')
  $('places').innerHTML = '<label>Scan a location</label>' + buttons
  $('quick').innerHTML = buttons
}
function receive(result) {
  data = result
  if (data.reset) {
    past = []
    future = []
    v = fresh()
    v.expanded = data.reset
    $('query').value = ''
    pending = null
    scrollReset = true
    $('modal').close()
    $('changes').scrollTop = 0
  }
  v.page = data.page
  document.body.classList.remove('start')
  $('status').innerHTML =
    '<i class="dot"></i>Scan complete · ' + num(data.files + data.folders) + ' items in view'
  $('skipped').hidden = !(data.links + data.errors)
  $('skipped').textContent = num(data.links + data.errors) + ' skipped'
  $('back').disabled = !past.length
  $('forward').disabled = !future.length
  $('up').disabled = data.crumbs.length < 2 && !data.search
  $('shortcut').hidden = !!v.query
  $('clearSearch').hidden = !v.query
  drawOverview()
  drawRows()
  drawDiff()
  if (data.report) showReport(data.report)
  else if (v.review && data.diff.items.length && !pending && data.ticket) review()
}
function drawOverview() {
  let crumbs = []
  for (const c of data.crumbs) {
    if (c.id === 0) {
      let parts = c.name.split('\\').filter(Boolean)
      let label = parts.length > 3 ? [parts[0], '…', ...parts.slice(-2)] : parts
      crumbs.push(
        '<button data-action="go" data-id="0" title="Scan root • ' +
          esc(c.name) +
          '">' +
          icon('drive', 18) +
          label.map(esc).join(icon('more', 13)) +
          '</button>',
      )
    } else crumbs.push('<button data-action="go" data-id="' + c.id + '">' + esc(c.name) + '</button>')
  }
  if (data.search)
    crumbs.push('<button data-action="clearSearch">Search results ' + icon('x', 14) + '</button>')
  $('crumbs').innerHTML = crumbs.join(icon('more', 13))
  $('crumbs').scrollLeft = $('crumbs').scrollWidth
  const groups = data.groups
    .map((n, i) => ({ n, i }))
    .filter((g) => g.n)
    .sort((a, b) => b.n - a.n)
  const label = (i, n) => types[i] + ' · ' + bytes(n) + ' · ' + ((100 * n) / data.size).toFixed(1) + '%'
  $('overview').innerHTML =
    '<div class="stats"><strong>' +
    bytes(data.size) +
    '</strong><i class="divider"></i>' +
    countLabel(data.files, 'file') +
    ' <span>·</span> ' +
    countLabel(data.folders, 'folder') +
    (data.search ? ' in scan' : '') +
    '</div>' +
    (groups.length
      ? '<div class="bar">' +
        groups
          .map(
            ({ i, n }) =>
              '<span title="' + label(i, n) + '" style="flex:' + n + ';background:' + colors[i] + '"></span>',
          )
          .join('') +
        '</div>' +
        '<div class="legend">' +
        groups
          .map(
            ({ i, n }) =>
              '<div class="key" title="' +
              label(i, n) +
              '"><i style="background:' +
              colors[i] +
              '"></i>' +
              types[i] +
              ' <span>' +
              bytes(n) +
              '</span></div>',
          )
          .join('') +
        '</div>'
      : '')
}
function paging(page, len, action) {
  return (
    '<div class="paging"><button class="icon" data-action="' +
    action +
    '" data-id="' +
    (page - 1) +
    '" ' +
    (!page ? 'disabled' : '') +
    ' title="Previous page">' +
    icon('left') +
    '</button>' +
    num(page * data.pageSize + 1) +
    ' – ' +
    num(Math.min(len, (page + 1) * data.pageSize)) +
    ' of ' +
    num(len) +
    '<button class="icon" data-action="' +
    action +
    '" data-id="' +
    (page + 1) +
    '" ' +
    ((page + 1) * data.pageSize >= len ? 'disabled' : '') +
    ' title="Next page">' +
    icon('right') +
    '</button></div>'
  )
}
const wires = ['#80b38c', '#80a7cd', '#bc99d6', '#d4a564', '#71babe']
const wire = (depth) => wires[depth % wires.length]
let reveal = null,
  lastTop = 0
function treeBranch(e, open) {
  const lines = (e.branch || [])
    .map(([parent, continues], depth) => {
      const elbow = depth === e.level - 1
      if (!continues && !elbow) return ''
      return (
        '<i data-parent="' +
        parent +
        '" class="guide ' +
        (elbow ? 'elbow ' : '') +
        (continues ? '' : 'last') +
        '" style="--depth:' +
        depth +
        ';--wire:' +
        wire(depth) +
        '"></i>'
      )
    })
    .join('')
  const expandable = e.children && !data.search
  const arrow = expandable
    ? '<button class="expand" aria-expanded="' +
      open +
      '" aria-label="' +
      (open ? 'Collapse ' : 'Expand ') +
      esc(e.name) +
      '" title="' +
      (open ? 'Collapse' : 'Expand') +
      '" data-action="expand" data-id="' +
      e.id +
      '">' +
      icon(open ? 'open' : 'more', 16, 2) +
      '</button>'
    : ''
  const stem = open && expandable ? '<i class="stem" data-parent="' + e.id + '"></i>' : ''
  return (
    '<div class="branch" style="--level:' +
    e.level +
    '">' +
    lines +
    '</div>' +
    '<div class="joint ' +
    (expandable ? (open ? 'open' : '') : e.level ? 'leaf' : '') +
    '" style="--wire:' +
    wire(expandable ? e.level : Math.max(0, e.level - 1)) +
    '">' +
    arrow +
    stem +
    '</div>'
  )
}
const results = $('results')
function panTree() {
  results.style.setProperty('--pan', results.scrollLeft + 'px')
  results.classList.toggle('panned', results.scrollLeft > 0)
}
function visibleDepth() {
  const height = results.querySelector('.row')?.offsetHeight
  if (!height) return 0
  const top = Math.floor(results.scrollTop / height)
  const bottom = Math.ceil((results.scrollTop + results.clientHeight) / height)
  return Math.max(0, ...data.rows.slice(top, bottom).map((e) => e.level))
}
function alignTree(level) {
  const box = results.querySelector('.treebox')
  if (!box) return
  const step = parseFloat(getComputedStyle(results).getPropertyValue('--step'))
  const room = Math.max(0, box.clientWidth - 216)
  results.scrollLeft = Math.max(0, level * step - room)
}
function fitTree() {
  const box = results.querySelector('.treebox')
  if (!box) {
    results.style.setProperty('--extra', '0px')
    return
  }
  const step = parseFloat(getComputedStyle(results).getPropertyValue('--step'))
  const depth = Math.max(0, ...data.rows.map((e) => e.level))
  const room = Math.max(0, box.clientWidth - 216)
  const extra = Math.max(0, depth * step - room)
  results.style.setProperty('--extra', extra + 'px')
  if (reveal) {
    const row = results.querySelector('[data-row="' + reveal.id + '"]')
    const next = row?.nextElementSibling
    if (reveal.opening && next) {
      const delta =
        next.getBoundingClientRect().bottom - results.getBoundingClientRect().top - results.clientHeight
      if (delta > 0) results.scrollTop += delta
    }
    alignTree(Math.min(depth, reveal.level))
    reveal = null
  } else if (scrollReset || extra !== fitTree.extra) {
    alignTree(visibleDepth())
  }
  fitTree.extra = extra
  lastTop = results.scrollTop
  $('tableHead').style.paddingRight =
    'calc(var(--pad) + ' + (results.offsetWidth - results.clientWidth) + 'px)'
  panTree()
}
results.addEventListener(
  'scroll',
  () => {
    if (results.scrollTop !== lastTop) {
      lastTop = results.scrollTop
      if (results.scrollWidth > results.clientWidth) alignTree(visibleDepth())
    }
    panTree()
  },
  { passive: true },
)
new ResizeObserver(layoutTable).observe(results)
function highlight(row) {
  results.querySelectorAll('.lit,.directParent').forEach((el) => el.classList.remove('lit', 'directParent'))
  const trail = $('trail')
  trail.hidden = true
  if (!row || data.search) return
  const e = data.rows.find((entry) => entry.id === +row.dataset.row)
  if (!e?.level) return
  results.querySelector('.row[data-row="' + e.parent + '"]')?.classList.add('directParent')
  results.querySelectorAll('[data-parent="' + e.parent + '"]').forEach((el) => el.classList.add('lit'))
  const path = e.path.split('\\')
  const parent = path.pop()
  trail.innerHTML =
    icon('folder', 14) +
    '<span class="ell"><bdi>' +
    esc(path.join('\\')) +
    ' \\ <b>' +
    esc(parent) +
    '</b></bdi></span>'
  trail.title = e.path
  trail.hidden = false
}
results.addEventListener('mouseover', (event) => {
  const row = event.target.closest('.row')
  if (row && !row.contains(event.relatedTarget)) highlight(row)
})
results.addEventListener('mouseleave', () => highlight(null))
results.addEventListener('focusin', (event) => highlight(event.target.closest('.row')))
results.addEventListener('focusout', () => highlight(null))
function drawRows() {
  $('sectionTitle').innerHTML = data.search
    ? 'Search results<small>' + num(data.len) + ' matches</small>'
    : 'File explorer'
  $('filter').innerHTML = icon('filter', 16) + filters[v.filter] + icon('open', 14)
  $('filters').innerHTML =
    '<label>Search entire scan</label>' +
    Object.entries(filters)
      .map(
        ([k, title]) =>
          '<button data-action="filter" data-key="' +
          k +
          '">' +
          title +
          '<span class="spacer"></span>' +
          (v.filter === k ? icon('check') : '') +
          '</button>',
      )
      .join('')
  const col = (key, name) =>
    '<button class="' +
    key +
    (v.sort === key ? ' sorted' : '') +
    '" data-action="sort" data-key="' +
    key +
    '">' +
    name +
    (v.sort === key ? icon(v.asc ? 'up' : 'down', 14, 2) : '') +
    '</button>'
  drawHeaders([
    col('name', 'Name'),
    col('size', 'Size'),
    '<span title="Share of the current folder or scan">Share</span>',
    col('files', 'Files'),
    col('date', 'Modified'),
  ])
  let old = $('results').scrollTop
  $('results').innerHTML =
    data.rows
      .map((e) => {
        const open = v.expanded.includes(e.id),
          checked = e.checked !== null,
          included = checked && e.checked !== e.id
        const ratio = data.size ? (100 * e.size) / data.size : 0
        const name = esc(e.name),
          full = esc(e.path || data.crumbs.map((c) => c.name).join('\\'))
        const check =
          '<button role="checkbox" aria-checked="' +
          (checked ? 'true' : e.partial ? 'mixed' : 'false') +
          '" title="' +
          (included
            ? 'Included with a selected parent folder'
            : checked
              ? 'Remove from diff'
              : 'Add to cleanup diff') +
          '" aria-label="Select ' +
          name +
          '" class="check ' +
          (checked ? 'on' : e.partial ? 'partial' : '') +
          '" data-action="toggle" data-id="' +
          e.id +
          '" ' +
          (included ? 'disabled' : '') +
          '>' +
          (checked ? icon('check', 14, 3) : e.partial ? icon('minus', 14, 3) : '') +
          '</button>'
        const item = e.dir
          ? '<button class="ell" data-action="go" data-id="' + e.id + '">' + name + '</button>'
          : '<span class="filename ell">' + name + '</span>'
        return (
          '<div class="row grid ' +
          (checked ? 'checked ' : '') +
          (data.search ? 'found' : '') +
          '" data-row="' +
          e.id +
          '"><div class="line"><span class="depth" title="Depth ' +
          e.level +
          '">' +
          e.level +
          '</span>' +
          check +
          '<div class="treebox">' +
          treeBranch(e, open) +
          glyph(e, open) +
          '<div class="item" title="' +
          full +
          '\\' +
          name +
          '">' +
          item +
          (data.search
            ? '<button class="ell parent" title="Go to ' +
              full +
              '" data-action="go" data-id="' +
              e.parent +
              '">' +
              full +
              '</button>'
            : '') +
          '</div></div></div>' +
          '<span class="size" title="' +
          num(e.size) +
          ' bytes">' +
          bytes(e.size) +
          '</span><div class="share"><div class="track"><i style="width:' +
          ratio +
          '%;min-width:' +
          (ratio ? 2 : 0) +
          'px"></i></div><span>' +
          (ratio > 0 && ratio < 0.1 ? '&lt;0.1' : ratio.toFixed(1)) +
          '%</span></div>' +
          '<span>' +
          (e.dir ? num(e.files) : '—') +
          '</span><span class="date">' +
          (e.modified ? dateFmt.format(e.modified * 1000) : '—') +
          '</span></div>'
        )
      })
      .join('') ||
    '<div class="empty">' +
      icon(data.search ? 'search' : 'folder', 34) +
      '<b>' +
      (data.search ? 'No matches' : 'This folder is empty') +
      '</b>' +
      (data.search ? 'Try another name or clear the filter.' : '') +
      '</div>'
  $('pages').hidden = data.len <= data.pageSize
  $('pages').innerHTML = paging(data.page, data.len, 'page')
  results.scrollTop = scrollReset ? 0 : old
  layoutTable()
  scrollReset = false
  highlight(results.querySelector('.row:hover'))
}
function drawDiff() {
  const d = data.diff
  $('badge').textContent = $('counter').textContent = num(d.items.length)
  $('clear').hidden = !d.items.length
  const groups = new Map()
  for (const item of d.items) {
    if (!groups.has(item.path)) groups.set(item.path, [])
    groups.get(item.path).push(item)
  }
  let html = ''
  for (const [path, items] of groups) {
    html +=
      '<div class="path" title="' +
      esc(path) +
      '">' +
      icon('folder', 15) +
      '<span class="ell" dir="rtl"><bdi>' +
      esc(path) +
      '</bdi></span></div>'
    for (const e of items) {
      html +=
        '<div class="diffLine"><i>' +
        icon('minus', 15, 2.6) +
        '</i><b class="ell" title="' +
        esc(e.name) +
        '">' +
        esc(e.name) +
        (e.dir ? '\\<em>' + num(e.files) + ' files</em>' : '') +
        '</b><small>' +
        bytes(e.size) +
        '</small><button data-action="toggle" data-id="' +
        e.id +
        '" class="icon" title="Remove from diff">' +
        icon('x', 15) +
        '</button></div>'
    }
  }
  $('changes').innerHTML =
    html ||
    '<div class="empty">' +
      icon('diff', 36, 1.3) +
      '<b>No changes selected</b>Check files or folders to preview their removal here.</div>'
  $('summary').innerHTML =
    '<div class="footLine">Selected size<span>' +
    num(d.files) +
    (d.files === 1 ? ' file' : ' files') +
    '</span></div><strong title="' +
    num(d.bytes) +
    ' bytes">' +
    bytes(d.bytes) +
    '</strong><div class="before"><span>Scan total</span><b>' +
    bytes(data.total) +
    '</b>' +
    icon('right', 16) +
    '<b>' +
    bytes(data.total - d.bytes) +
    '</b></div><button id="review" data-action="review" class="primary" ' +
    (!d.items.length ? 'disabled' : '') +
    '>' +
    icon('eye', 18) +
    'Review changes</button>'
}
function modal(title, html, buttons = '', wide = false, locked = false) {
  $('modal').classList.toggle('wide', wide)
  $('content').innerHTML =
    '<div class="modalHead"><i>' +
    icon('diff', 20) +
    '</i><strong>' +
    title +
    '</strong>' +
    (locked ? '' : '<button class="icon" data-action="close" title="Close">' + icon('x') + '</button>') +
    '</div>' +
    html +
    (buttons ? '<div class="actions">' + buttons + '</div>' : '')
  if (!$('modal').open) $('modal').showModal()
}
function review() {
  const d = data.diff
  const lines = d.lines
    .map(
      (e) =>
        '<div class="diffLine"><i>' +
        icon('minus', 14, 2.6) +
        '</i><b>' +
        esc(e.path) +
        (e.dir ? '\\' : '') +
        '</b><small>' +
        (e.dir ? 'folder' : bytes(e.size)) +
        '</small></div>',
    )
    .join('')
  modal(
    'Review cleanup diff',
    '<div class="changeStats"><strong>' +
      bytes(data.total) +
      '</strong>' +
      icon('right') +
      '<strong>' +
      bytes(data.total - d.bytes) +
      '</strong><span class="spacer"></span>' +
      countLabel(d.files, 'file') +
      ' · ' +
      countLabel(d.count - d.files, 'folder') +
      ' · −' +
      bytes(d.bytes) +
      '</div>' +
      '<div class="list"><div class="path">@@ ' +
      esc(data.crumbs[0].name) +
      ' @@</div>' +
      lines +
      '</div>' +
      (d.count > data.pageSize ? paging(d.page, d.count, 'diffPage') : ''),
    '<small>All ' +
      num(d.items.length) +
      ' selected ' +
      (d.items.length === 1 ? 'item' : 'items') +
      '</small><button class="bordered" id="copy" data-action="copy">' +
      icon('copy', 16) +
      'Copy summary</button>' +
      '<button class="primary" data-action="confirmBin">' +
      icon('bin', 17) +
      'Move to Recycle Bin</button>',
    true,
  )
}
function confirmBin() {
  if (!v.review || !data.ticket || pending) return
  const d = data.diff
  const entries = d.items
    .map((e) => '<div>' + esc(e.path.replace(/\\$/, '') + '\\' + e.name) + (e.dir ? '\\' : '') + '</div>')
    .join('')
  modal(
    'Move to Recycle Bin?',
    '<div class="message"><p>Move <b>' +
      num(d.items.length) +
      ' selected ' +
      (d.items.length === 1 ? 'item' : 'items') +
      ' (' +
      bytes(d.bytes) +
      ')</b>, including all reviewed folder contents?</p>' +
      '<div class="targets">' +
      entries +
      '</div><p>You can restore moved items from the Windows Recycle Bin. Disk space is released when the bin is emptied.</p></div>',
    '<button class="bordered" data-action="backReview">Cancel</button><button class="primary" data-action="moveBin">' +
      icon('bin') +
      'Move to Recycle Bin</button>',
  )
  document.querySelector('[data-action=backReview]').focus()
}
function moveBin() {
  if (!v.review || !data.ticket || pending) return
  const ticket = data.ticket
  data.ticket = null
  pending = { op: 'recycle', running: true }
  clearTimeout(timer)
  modal(
    'Moving to Recycle Bin',
    '<div class="message"><div id="moving">Checking selected items…</div><progress></progress></div>',
    '',
    false,
    true,
  )
  window.ipc.postMessage(JSON.stringify({ op: 'recycle', ticket }))
}
function moving([n, total]) {
  if ($('moving')) $('moving').textContent = 'Checking and moving item ' + num(n) + ' of ' + num(total) + '…'
}
function expired() {
  pending = null
  dismiss()
  modal(
    'Review needed',
    '<div class="message">The selection changed. Review the latest diff before moving anything.</div>',
  )
}
function showReport(r) {
  if (r.error) {
    expired()
    return
  }
  const failed = r.failed.map((e) => '<p><b>' + esc(e.path) + '</b><br>' + esc(e.reason) + '</p>').join('')
  const title = failed
    ? r.moved
      ? 'Some items need attention'
      : 'No moves confirmed'
    : 'Moved to Recycle Bin'
  modal(
    title,
    '<div class="message">' +
      (r.moved
        ? '<p><b>' +
          num(r.moved) +
          ' ' +
          (r.moved === 1 ? 'item' : 'items') +
          ' · ' +
          bytes(r.bytes) +
          '</b> moved. To restore, open the Windows Recycle Bin and choose Restore.</p>'
        : '') +
      (failed
        ? '<p>' +
          num(r.failed.length) +
          ' still selected. Check the paths below and rescan before retrying.</p><div class="targets">' +
          failed +
          '</div>'
        : '') +
      '</div>',
    '<button class="primary" data-action="close">Done</button>',
  )
}
function copy() {
  const d = data.diff
  const summary = [
    'Prune cleanup preview',
    '@@ ' + data.crumbs[0].name + ' @@',
    ...d.items.map(
      (e) =>
        '- ' + e.path.replace(/\\$/, '') + '\\' + e.name + (e.dir ? '\\' : '') + '  (' + bytes(e.size) + ')',
    ),
    num(d.files) + ' files, ' + num(d.bytes) + ' bytes selected',
    bytes(data.total) + ' -> ' + bytes(data.total - d.bytes),
  ].join('\r\n')
  const field = document.createElement('textarea')
  field.value = summary
  field.style.position = 'absolute'
  field.style.opacity = 0
  $('content').append(field)
  field.select()
  $('copy').textContent = document.execCommand('copy') ? 'Copied' : 'Copy failed'
  field.remove()
}
function dismiss() {
  if (pending?.op === 'recycle') return
  if (pending?.running) {
    cancel()
    return
  }
  $('modal').close()
  pending = null
  v.review = false
  v.diffPage = 0
}
$('modal').oncancel = (e) => {
  e.preventDefault()
  dismiss()
}
function scan(op, id) {
  pending = { op, id }
  if (data?.diff.items.length) {
    modal(
      'Start a new scan?',
      '<div class="message">A successful scan replaces this index and clears your cleanup selection. Your files stay untouched.</div>',
      '<button class="bordered" data-action="close">Keep current scan</button><button class="primary" data-action="start">Continue</button>',
    )
  } else start()
}
function start() {
  pending.running = true
  clearTimeout(timer)
  modal('Preparing scan', '<div class="message">Waiting for a location…</div>', '', false, true)
  request(pending.op, pending.id)
}
function progress([files, folders, path]) {
  if (!pending || pending.canceled) return
  if (path)
    modal(
      'Scanning files',
      '<div class="message"><p>' + esc(path) + '</p><div id="count"></div><progress></progress></div>',
      '<button class="bordered" data-action="cancel">Cancel scan</button>',
      false,
      true,
    )
  if ($('count')) $('count').textContent = num(files) + ' files · ' + num(folders) + ' folders'
}
function cancel() {
  if (pending?.running) {
    pending.canceled = true
    window.ipc.postMessage('cancel')
    if ($('count')) $('count').textContent = 'Stopping…'
  }
}
function stopped(message) {
  pending = null
  dismiss()
  if (message) modal('Scan unavailable', '<div class="message">' + esc(message) + '</div>')
  updateView()
}
function closeMenus() {
  for (const m of document.querySelectorAll('.menu')) m.hidden = true
}
document.addEventListener('click', (event) => {
  const b = event.target.closest('button')
  const menu = b?.id === 'source' ? $('places') : b?.id === 'filter' ? $('filters') : null
  const show = menu?.hidden
  closeMenus()
  if (menu) {
    menu.hidden = !show
    return
  }
  if (!b) {
    const row = event.target.closest('[data-row]')
    if (row && !window.getSelection().toString()) request('toggle', +row.dataset.row)
    return
  }
  const id = +b.dataset.id,
    key = b.dataset.key,
    action = b.dataset.action || b.id
  switch (action) {
    case 'pick':
    case 'scan':
    case 'refresh':
      scan(action, id)
      break
    case 'showDiff':
    case 'hideDiff':
      toggleDiff()
      break
    case 'start':
      start()
      break
    case 'cancel':
      cancel()
      break
    case 'close':
      dismiss()
      break
    case 'review':
      clearTimeout(timer)
      v.review = true
      request()
      break
    case 'confirmBin':
      confirmBin()
      break
    case 'backReview':
      review()
      break
    case 'moveBin':
      moveBin()
      break
    case 'copy':
      copy()
      break
    case 'clear':
    case 'toggle':
      request(action, id)
      break
    case 'back':
      historyMove(past, future)
      break
    case 'forward':
      historyMove(future, past)
      break
    case 'up':
      navigate(data.crumbs.at(-2)?.id || 0)
      break
    case 'go':
      navigate(id)
      break
    case 'expand': {
      const opening = !v.expanded.includes(id)
      reveal = { id, opening, level: data.rows.find((e) => e.id === id).level + (opening ? 1 : 0) }
      v.expanded = opening ? [...v.expanded, id] : v.expanded.filter((x) => x !== id)
      request()
      break
    }
    case 'clearSearch':
      v.query = ''
      v.filter = ''
      v.page = 0
      updateView()
      break
    case 'filter':
      v.filter = key
      v.page = 0
      updateView()
      break
    case 'sort':
      v.asc = v.sort === key ? !v.asc : key === 'name'
      v.sort = key
      v.page = 0
      updateView()
      break
    case 'page':
      v.page = id
      updateView()
      break
    case 'diffPage':
      v.diffPage = id
      request()
      break
    case 'skipped':
      modal(
        'Skipped during scan',
        '<div class="message"><p>' +
          num(data.links) +
          ' reparse points (links, junctions or placeholders) skipped to avoid following redirects.</p><p>' +
          num(data.errors) +
          ' read errors. Totals include only accessible entries.</p>' +
          data.issues.map((s) => '<p>' + esc(s) + '</p>').join('') +
          '</div>',
      )
      break
  }
})
$('query').oninput = () => {
  v.query = $('query').value
  v.page = 0
  $('shortcut').hidden = !!v.query
  $('clearSearch').hidden = !v.query
  clearTimeout(timer)
  timer = setTimeout(updateView, 150)
}
document.addEventListener('keydown', (e) => {
  if ($('modal').open) return
  if (e.key === 'Escape') closeMenus()
  if (!data) return
  if (e.ctrlKey && e.key.toLowerCase() === 'b') {
    e.preventDefault()
    toggleDiff()
  }
  if (e.ctrlKey && ['k', 'f'].includes(e.key.toLowerCase())) {
    e.preventDefault()
    $('query').select()
  }
  if (e.key === 'Escape') {
    closeMenus()
    if (v.query || v.filter) $('clearSearch').click()
  }
  if (e.key === 'F5' || (e.ctrlKey && e.key.toLowerCase() === 'r')) {
    e.preventDefault()
    $('refresh').click()
  }
  if (e.altKey && ['ArrowLeft', 'ArrowRight', 'ArrowUp'].includes(e.key)) {
    e.preventDefault()
    $({ ArrowLeft: 'back', ArrowRight: 'forward', ArrowUp: 'up' }[e.key]).click()
  }
})
request('init')
