import {component$} from '@builder.io/qwik'
import {routeLoader$} from '@builder.io/qwik-city'
import {readFileSync,readdirSync} from 'node:fs'
import {marked} from 'marked'
export function onStaticGenerate(){
  return {params:readdirSync('content').map(file=>({slug:file.slice(0,-3)}))}
}
export const useArticle=routeLoader$(({params})=>marked.parse(readFileSync('content/'+params.slug+'.md','utf8')))
export default component$(()=>{
  const article=useArticle()
  return <main dangerouslySetInnerHTML={article.value}/>
})
