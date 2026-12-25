const group = name => [...document.querySelectorAll('['+name+']')]
function refresh() {
  const selected = name => group(name).find(el=>el.getAttribute('aria-pressed')==='true').getAttribute(name)
  const key = selected('data-host')+'-'+selected('data-view')
  for (const panel of group('data-chart')) panel.hidden = panel.dataset.chart !== key
  document.querySelector('#download').href = 'share/batch3-'+key+'.png'
}
for (const name of ['data-host','data-view']) {
  for (const button of group(name)) button.addEventListener('click',()=>{
    for (const el of group(name)) el.setAttribute('aria-pressed',String(el===button))
    refresh()
  })
}
refresh()
