import {readFileSync,readdirSync} from 'node:fs'
import {marked} from 'marked'
export function getStaticPaths(){
  return {paths:readdirSync('content').map(file=>'/'+file.slice(0,-3)),fallback:false}
}
export function getStaticProps({params}){
  return {props:{html:marked.parse(readFileSync('content/'+params.slug+'.md','utf8'))}}
}
export default function Page({html}){
  return <main dangerouslySetInnerHTML={{__html:html}}/>
}
