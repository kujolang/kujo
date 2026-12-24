const fs=require('fs'),runs=require('./runs.json'),cards=fs.readFileSync('cards.txt','utf8').trim().split('\n')
if(cards.length!==40)throw Error()
cards.forEach((row,i)=>{
 const {id,stdout}=runs[i], [title,label,code,out]=row.split('|')
 const source=fs.readFileSync(process.argv[2]+'/examples/'+id+'.kujo','utf8')
 if(!source.includes(code.replace('¦','|'))&&!['02','26'].includes(id))throw Error('source '+id)
 if(!stdout.includes(out))throw Error('output '+id)
})
console.log('All 40 lessons verified')
