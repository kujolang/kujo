const video = document.querySelector('video')
const labels = [
 'Kujo 1.12', 'Comprehensions and append', 'Selective imports', 'CSV and JSONL batches',
 'Grouping and ranking', 'Graph traversal', 'Integer vectors', 'Text and budget helpers',
 'Live AI and replay', 'Async order and cancellation', 'Process pipelines', 'File integrity',
 'Database pools', 'HTTP/2 and callbacks', 'CLI helpers', 'du, awk and jq',
 'Offline API and strict checks', 'Typed built-ins', 'Test exit codes', 'Rust source inventory',
 'Sorting memory', 'JSON array counts', 'Bytecode and native preview', 'Supported platforms', 'Upgrade'
]
const buttons = labels.map((label,index)=>{
 const at = index * 3.2
 const button = document.createElement('button')
 button.textContent = new Date(at*1000).toISOString().slice(14,19)+'  '+label
 button.onclick = ()=>{
   video.currentTime = at + 0.03
   video.scrollIntoView({block:'center'})
   video.play()
 }
 document.querySelector('#chapters').appendChild(button)
 return button
})
video.ontimeupdate = ()=>buttons.forEach((button,index)=>{
 button.setAttribute('aria-current',String(index===Math.floor(video.currentTime/3.2)))
})
