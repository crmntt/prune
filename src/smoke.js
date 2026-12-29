;(async () => {
  const assert = (expr, text) => {
    if (!expr) throw Error(text)
  }
  const until = async (fn) => {
    for (let i = 0; i < 200; i++) {
      if (fn()) return
      await new Promise((ok) => setTimeout(ok, 30))
    }
    throw Error('Timeout ' + fn)
  }
  await until(() => $('quick').children.length)
  assert(!data && document.body.classList.contains('start'), 'startup')
  $('quick').firstChild.click()
  await until(() => data && !pending)
  assert(data.diff.items.length === 0 && !document.body.classList.contains('start'), 'fresh scan')
  if (window.treeOnly) {
    const row = (e) => document.querySelector('[data-row="' + e.id + '"]')
    const find = (name) => data.rows.find((e) => e.name === name)
    const click = (e, sel) => row(e).querySelector(sel).click()
    for (const name of ['Studio', 'Atlas']) {
      const e = find(name)
      click(e, '.expand')
      await until(() => data.rows.some((c) => c.parent === e.id))
    }
    const builds = find('Builds')
    const box = (e, sel) => row(e).querySelector(sel).getBoundingClientRect()
    assert(
      getComputedStyle(row(find('Studio'))).backgroundColor !==
        getComputedStyle(row(find('Atlas'))).backgroundColor,
      'striping',
    )
    assert(row(builds).querySelectorAll('.guide').length === 2, 'branch connectors')
    const w = box(builds, '.treebox').width
    $('hideDiff').click()
    assert($('diff').hidden && box(builds, '.treebox').width > w + 180, 'collapse gives tree space')
    const grip = document.querySelector('.grip')
    const start = box(builds, '.treebox').width
    grip.dispatchEvent(new KeyboardEvent('keydown', { key: 'ArrowRight', bubbles: true }))
    assert(box(builds, '.treebox').width === start + 8, 'keyboard resize')
    // Synthetic pointers have no native capture target in a hidden WebView.
    grip.setPointerCapture = () => {}
    grip.dispatchEvent(new PointerEvent('pointerdown', { pointerId: 42, bubbles: true, clientX: 300 }))
    grip.dispatchEvent(new PointerEvent('pointermove', { pointerId: 42, bubbles: true, clientX: 410 }))
    grip.dispatchEvent(new PointerEvent('lostpointercapture', { pointerId: 42, bubbles: true }))
    assert(box(builds, '.treebox').width >= start + (window.innerWidth > 1080 ? 100 : 80), 'wide name column')
    grip.dispatchEvent(new MouseEvent('dblclick', { bubbles: true }))
    assert(box(builds, '.treebox').width === start, 'width reset')
    click(find('Old exports'), '.check')
    await until(() => $('badge').textContent === '1')
    click(find('backup.zip'), '.check')
    await until(() => $('badge').textContent === '2')
    $('showDiff').click()
    assert(!$('diff').hidden && data.diff.items.length === 2, 'selection survives panel toggle')
    function snapshot(kind) {
      const doc = document.documentElement.cloneNode(true)
      doc.querySelectorAll('script').forEach((el) => el.remove())
      doc.querySelector('#places').innerHTML = ''
      doc.querySelector('#quick').innerHTML = ''
      if (kind === 'review') {
        doc.querySelector('dialog').removeAttribute('open')
        doc
          .querySelector('body')
          .insertAdjacentHTML('beforeend', '<script>document.querySelector("dialog").showModal()<\/script>')
      }
      const path = data.crumbs[0].name
      const clean = doc.outerHTML
        .replaceAll(path, 'C:\\Tests\\Workspace')
        .replaceAll(path.split('\\').slice(0, -1).at(-1), 'Tests')
      window.ipc.postMessage(kind + ':<!DOCTYPE html>' + clean)
    }
    snapshot('snapshot')
    $('review').click()
    await until(() => $('modal').open)
    assert(data.diff.lines.length === 5 && data.ticket, 'real review')
    snapshot('review')
    dismiss()
    const x = box(builds, '.size').x,
      check = box(builds, '.check').x
    let folder = builds
    for (let depth = 2; depth < 14; depth++) {
      row(folder).querySelector('.expand').click()
      await until(() => data.rows.some((e) => e.level === depth + 1))
      const child = data.rows.find((e) => e.level === depth + 1)
      assert(
        Math.abs(box(child, '.joint').x - box(folder, '.joint').x - 26) < 1,
        'indent at ' + depth + ' in ' + window.innerWidth,
      )
      assert(box(child, '.item').width >= 140, 'name space at ' + depth)
      assert(
        box(child, '.item').bottom <= results.getBoundingClientRect().bottom,
        'child in view at ' + depth,
      )
      folder = child
    }
    assert(results.scrollLeft > 0, 'automatic horizontal pan')
    const before = box(folder, '.joint').x
    results.scrollLeft = 0
    panTree()
    assert(box(folder, '.joint').x > before, 'manual pan')
    results.scrollLeft = results.scrollWidth
    panTree()
    assert(
      Math.abs(box(folder, '.check').x - check) < 1 && Math.abs(box(folder, '.size').x - x) < 1,
      'pinned columns',
    )
    highlight(row(folder))
    assert(
      $('trail').textContent.includes('Source') &&
        row(data.rows.find((e) => e.id === folder.parent)).querySelector('.stem.lit'),
      'parent path',
    )
    $('hideDiff').click()
    resizeDivider(0, 65, columns)
    snapshot('wide')
    resetWidths()
    $('showDiff').click()
    row(builds).querySelector('.expand').click()
    await until(() => !find('Windows'))
    assert(results.scrollLeft < 80, 'collapse resets pan')
    window.ipc.postMessage('PASS')
    return
  }
  assert(data.files === 3 && data.rows.some((e) => e.name === 'Keep.txt'), 'actual scan')
  const candidates = data.rows.filter((e) => e.name.startsWith('Prune disposable'))
  document.querySelector('.check[data-id="' + candidates[0].id + '"]').click()
  await until(() => data.diff.items.length > 0)
  $('refresh').click()
  assert($('modal').open && !pending.running, 'clear warning')
  dismiss()
  assert(data.diff.items.length === 1, 'cancel preserved diff')
  $('refresh').click()
  start()
  cancel()
  await until(() => !pending)
  assert(data.diff.items.length === 1, 'cancel preserved index')
  document.querySelector('.check[data-id="' + candidates[1].id + '"]').click()
  await until(() => data.diff.items.length === 2)
  $('review').click()
  const action = (name) => document.querySelector('[data-action="' + name + '"]')
  await until(() => action('confirmBin'))
  const ticket = data.ticket
  action('confirmBin').click()
  assert(
    action('moveBin') && document.activeElement === action('backReview'),
    'confirmation defaults to cancel',
  )
  action('backReview').click()
  assert(action('confirmBin') && data.diff.items.length === 2, 'cancel kept both')
  action('confirmBin').click()
  action('moveBin').click()
  await until(() => data.report)
  assert(data.report.moved === 2 && !data.report.failed.length, JSON.stringify(data.report))
  assert(data.files === 1 && data.rows[0].name === 'Keep.txt' && !data.diff.items.length, 'post-move index')
  dismiss()
  window.ipc.postMessage(JSON.stringify({ op: 'recycle', ticket }))
  await until(() => $('modal').open && $('content').textContent.includes('Review needed'))
  dismiss()
  $('refresh').click()
  await until(() => !pending)
  assert(data.files === 1 && data.rows[0].name === 'Keep.txt', 'after re-scan')
  window.ipc.postMessage('PASS')
})().catch((e) => window.ipc.postMessage('FAIL ' + e.message + ' ' + e.stack))
