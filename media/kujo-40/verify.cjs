const fs=require('fs'),{execFileSync:run}=require('child_process'),cwd=process.argv[2],read=f=>fs.readFileSync(cwd+'/'+f,'utf8')
const course=JSON.parse(read('course.json'))
const results=course.lessons.map(({id,slug,stage,title,flags})=>{
 const file='examples/'+id+'.kujo'
 const stdout=run('kujo',['run','--untrusted',...flags,file],{cwd,encoding:'utf8'}).trim()
 console.log(id,stdout.replaceAll('\n',' / ').slice(0,85))
 return {id,slug,stage,title,flags,stdout}
})
if(results.length!==40)throw Error('Expected 40 lessons')
fs.writeFileSync('runs.json',JSON.stringify(results,null,2)+'\n')
